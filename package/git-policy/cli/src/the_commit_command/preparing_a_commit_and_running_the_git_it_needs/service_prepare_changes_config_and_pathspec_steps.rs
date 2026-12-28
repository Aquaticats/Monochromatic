//! What:
//!  The smaller steps of a service preparation:
//! the changes a commit makes,
//! whether the configuration needs native Git,
//! the pathspec file the private index reads,
//! and the ending of a commit whose corrections removed every change.
//! Why:
//!  `service_prepare.rs` holds the preparation itself;
//! these depend on nothing in it,
//! so they are a file it uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await changesOf(...); configNeedsNative(snapshot); await pathspecFileFor(...); await normalized(...)
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::CommitRegion;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_conclusion::events_with_summary;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_no_change::{
    NO_CHANGE_CODE,
    NO_CHANGE_CORE_ID,
    no_change_message,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionResult,
    TransactionStop,
    failed,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::{
    CaptureIndexes,
    indexed_request,
};
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file;
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::IndexPaths;
use crate::the_background_commit_helper::landing_commits::service_land_follow::update_index;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::Prepared;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{ALLOWED_MODES, Change, MAX_CHANGES, is_object_name, is_plain_path};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::AddedPath;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::{
    layout_and_base,
    spelled_named_paths,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_element_words::{
    excludes_paths,
    pattern_characters_are_literal,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_selection::{
    Selected,
    selection_items,
};
/// The worktree completion install that also accepts a retry's winning commit bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installAddedWorktreeFiles, installAddedWorktreeFilesAfterACommit } from './worktree_completion';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion::{
    install_added_worktree_files,
    install_added_worktree_files_after_a_commit,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The all-zero object name of the repository's hash length,
/// standing for a branch that does not exist yet.
pub fn zero_object(empty_tree: &str) -> String {
    return "0".repeat(empty_tree.len());
}

/// The changes between the base and the private index:
/// path,
/// mode and object,
/// deletions as no object.
/// Nothing when the embedded route cannot carry them.
pub fn changes_of(
    context: &GitContext,
    cwd: &Path,
    indexes: &CaptureIndexes,
    base: &str,
) -> Result<Option<Vec<Change>>, TransactionStop> {
    let arguments: Vec<String> = [
        "diff-index",
        "--cached",
        "-r",
        "--raw",
        "-z",
        "--no-renames",
        "--no-abbrev",
        base,
    ]
    .map(String::from)
    .to_vec();
    let output = run_git_checked(
        context,
        &indexed_request(
            context,
            cwd,
            &arguments,
            Some(indexes.commit_index.as_path()),
            Some(indexes.object_directory.as_path()),
        ),
    )?;
    // The listing is read as the bytes Git wrote: the header is text, and the name after it is a name and not text.
    let mut fields = output.stdout.split(ends_a_field).filter(is_not_empty_field);
    let mut changes: Vec<Change> = Vec::new();
    while let Some(raw_header) = fields.next() {
        let Some(named) = fields.next() else {
            return Ok(None);
        };
        let Ok(header) = std::str::from_utf8(raw_header) else {
            return Ok(None);
        };
        let parts: Vec<&str> = header.trim_start_matches(':').split(' ').collect();
        let [_, new_mode, _, new_name, status] = parts.as_slice() else {
            return Ok(None);
        };
        let deletion: bool = status.starts_with('D');
        let mode: u32 = if deletion {
            ALLOWED_MODES[0]
        } else {
            u32::from_str_radix(new_mode, 8).unwrap_or(0)
        };
        let path: PathBuf = PathBuf::from(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(named));
        if !is_plain_path(path.as_path())
            || !ALLOWED_MODES.contains(&mode)
            || (!deletion && !is_object_name(new_name))
        {
            return Ok(None);
        }
        changes.push(Change {
            path,
            mode,
            blob: if deletion {
                None
            } else {
                Some((*new_name).to_string())
            },
        });
        if changes.len() > MAX_CHANGES {
            return Ok(None);
        }
    }
    return Ok(Some(changes));
}

/// Whether a byte ends a field of Git's `-z` output.
fn ends_a_field(byte: &u8) -> bool {
    return *byte == b'\0';
}

/// What:
///  Whether a field of `git diff-index -z` output is not empty.
/// Why:
///  The output ends in a NUL,
/// so splitting at NUL leaves an empty field at the end that is no field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNotEmptyField = (field: string) => field !== '';
/// ```
pub(crate) fn is_not_empty_field(field: &&[u8]) -> bool {
    return !field.is_empty();
}

/// Whether the repository's configuration signs commits:
/// `commit.gpgsign` is set to anything but a false word.
pub fn config_signs(snapshot: Option<&ConfigSnapshot>) -> bool {
    let Some(found) = snapshot else { return false };
    for entry in found.entries().iter() {
        let value: String = match entry.value.as_deref() {
            Some(bytes) => String::from_utf8_lossy(bytes).to_lowercase(),
            None => String::new(),
        };
        if entry.key == "commit.gpgsign" && !["false", "no", "off", "0"].contains(&value.as_str()) {
            return true;
        }
    }
    return false;
}

/// Whether the repository's configuration makes native `git commit` do something the service does not:
/// sign,
/// apply a template or a clean-up mode,
/// use another message encoding or another comment character,
/// or change trailers.
pub fn config_needs_native(snapshot: Option<&ConfigSnapshot>) -> bool {
    let Some(found) = snapshot else { return true };
    for entry in found.entries().iter() {
        // A signing request is the one native key whose false words mean it does not ask for anything.
        if entry.key == "commit.gpgsign" {
            let value: String = match entry.value.as_deref() {
                Some(bytes) => String::from_utf8_lossy(bytes).to_lowercase(),
                None => String::new(),
            };
            if !["false", "no", "off", "0"].contains(&value.as_str()) {
                return true;
            }
            continue;
        }
        if crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_configuration::is_native_commit_key(entry.key.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The pathspec file the private index reads,
/// for a source named on the command line.
/// Why:
///   A regular file is read where it is named,
/// and the name is the caller's bytes:
/// a file name that is not UTF-8 is opened as the person typed it,
///  and a spelling with replacement characters would name another file (`path_bytes.rs`).
/// standard input was read once,
/// before the first preparation,
/// and is written into each preparation's scratch directory,
/// because a second read would see nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathspecFileFor(scratch, cwd, source, stdinBytes)
/// ```
pub(crate) fn pathspec_file_for(
    scratch: &Path,
    cwd: &Path,
    source: Option<&Path>,
    standard_input: Option<&[u8]>,
) -> std::io::Result<Option<PathBuf>> {
    let Some(named) = source else { return Ok(None) };
    if named.as_os_str() != "-" {
        return Ok(Some(if named.is_absolute() {
            named.to_path_buf()
        } else {
            cwd.join(named)
        }));
    }
    let snapshot: PathBuf = scratch.join(crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::PATHSPEC_INPUT_NAME);
    write_private_file(snapshot.as_path(), standard_input.unwrap_or_default())?;
    return Ok(Some(snapshot));
}

/// The file a `--pathspec-from-file` option names,
/// as the path the preparation reads.
/// Why:
///   The option's value is a position in the command line,
///  and its bytes are the file name a person typed,
/// so the value is turned into a path without ever being spelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = pathOf(valueBytes(arguments, value))
/// ```
fn names_a_file(
    arguments: &[OsString],
    value: crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionValue,
) -> PathBuf {
    let bytes: &[u8] = crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::value_bytes(arguments, value);
    return PathBuf::from(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(bytes));
}

/// What:
///  The file the private index reads a pathspec list from,
/// or nothing when the line names none.
/// Why:
///   A pathspec file named `-` is read once,
/// before the first preparation,
/// and written into each preparation's scratch directory,
/// because a second read would see nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = thePathspecFile({ region, arguments, scratch, cwd, standardInput });
/// ```
///
/// # Errors
///
/// `TransactionStop::Message` when the file cannot be written.
pub(crate) fn the_pathspec_file(
    region: &CommitRegion,
    arguments: &[OsString],
    scratch: &Path,
    cwd: &Path,
    standard_input: Option<&[u8]>,
) -> Result<Option<PathBuf>, TransactionStop> {
    let mut source: Option<PathBuf> = None;
    if let Some(value) = region.pathspec_from_file {
        source = Some(names_a_file(arguments, value));
    }
    return match pathspec_file_for(scratch, cwd, source.as_deref(), standard_input) {
        Ok(made) => Ok(made),
        Err(error) => Err(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::failed(format!(
            "reading the pathspec file failed: {error}"
        ))),
    };
}

/// The ending of a commit whose corrections removed every change:
/// the index entries and the worktree copies of the corrected files are reconciled with the base,
/// and the command says so and exits 1.
pub(crate) fn normalized(
    invocation: &CommitInvocation<'_>,
    capture: &InvocationCapture,
    base: &str,
    committed: &[Vec<u8>],
    records: &[AddedPath],
    winning_commit: Option<&str>,
    settled: &(Vec<PolicyEvent>, u64, Vec<Vec<u8>>),
) -> Result<Prepared, TransactionStop> {
    let (events, passes, changed_paths) = settled;
    if let Err(code) = update_index(
        invocation.context,
        capture.layout.repository_root.as_path(),
        capture.layout.real_index_path.as_path(),
        base,
        IndexPaths::Named(committed),
    ) {
        return Err(failed(format!(
            "the index could not be reconciled with the corrected files: {}",
            code.word()
        )));
    }
    let completed = match winning_commit {
        Some(commit) => install_added_worktree_files_after_a_commit(
            invocation.context,
            invocation.cwd,
            capture.layout.repository_root.as_path(),
            records,
            commit,
        ),
        None => install_added_worktree_files(capture.layout.repository_root.as_path(), records),
    };
    let completion = match completed {
        Ok(done) => done,
        Err(error) => return Err(TransactionStop::Message(error.0)),
    };
    let mut summary: Vec<PolicyEvent> =
        events_with_summary(events.clone(), *passes, changed_paths.as_slice());
    summary.push(PolicyEvent::CoreFinding {
        core_id: NO_CHANGE_CORE_ID,
        code: NO_CHANGE_CODE,
        message: no_change_message(completion.conflicted.as_slice()),
    });
    return Ok(Prepared::Ended(TransactionResult {
        events: summary,
        exit_code: 1,
        landed_oid: None,
        uses_lfs: false,
    }));
}

/// What:
///  The exact path names an explicit-path selection asked this commit to record,
///  at repository-relative paths.
/// Why:
///  A path the person named whose bytes equal the base appears in no change list,
///  yet a held replay needs its name to apply a take-back of an earlier held commit's change there.
///  Only exact file names are returned:
///  a directory or pattern stays Git's to resolve and keeps today's behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsOfSelection = (context, cwd, selection) => selection.mode === 'explicit-path' ? exactNamedPaths(items) : [];
/// ```
pub(crate) fn named_paths_of_selection(
    context: &GitContext,
    cwd: &Path,
    selection: &IndexSelection<'_>,
) -> Vec<Vec<u8>> {
    if selection.mode != TransactionMode::ExplicitPath {
        return Vec::new();
    }
    let Selected::Items(items) = selection_items(selection) else {
        return Vec::new();
    };
    for item in &items {
        if excludes_paths(item.as_os_str()) {
            return Vec::new();
        }
    }
    let Some((layout, base)) = layout_and_base(context, cwd) else {
        return Vec::new();
    };
    let literal: bool = pattern_characters_are_literal(context);
    let mut named: Vec<Vec<u8>> = Vec::new();
    for item in &items {
        let one: [&OsString; 1] = [item];
        let Some(spelled) =
            spelled_named_paths(&one, base.as_path(), layout.prefix.as_slice(), literal)
        else {
            continue;
        };
        for path in spelled {
            if !named.contains(&path) {
                named.push(path);
            }
        }
    }
    if named.len() > MAX_CHANGES {
        return Vec::new();
    }
    return named;
}

/// Controls for the pathspec file the private index reads stay out of the release executable.
#[cfg(test)]
#[path = "service_prepare_changes_config_and_pathspec_steps_tests.rs"]
mod tests;
