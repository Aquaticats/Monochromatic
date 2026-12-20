//! What:
//!  The commits real Git builds for the commit service:
//! an editor,
//! a signature,
//! and every command line the service does not build itself.
//! Why:
//!  Git owns the editor,
//! the signer and the message semantics of whatever the service cannot embed,
//! so this module points real `git commit` at a thin scratch repository (its `HEAD` and branch at the base,
//! the policy-settled private index,
//!  the real configuration included,
//! every hook off) whose new objects go straight into the real object store.
//! Nothing is locked and nothing is registered:
//! the scratch repository sits inside the commit's own scratch directory,
//! is removed with it,
//! and the commit it makes is only an object until the service moves the branch to it by compare-and-swap
//!  (`doc/planning/cli-git-resident-service.md`,
//! "Commits Git builds").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { commit, parents } = await buildWithGit({ context, cwd, capture, scratch, commitIndex, arguments });
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_args::{
    resolve_private_commit_args,
    split_commit_invocation,
    without_all_flag,
};
/// The build phase's stretches,
/// which the creation and Git's build mark as they go.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
/// The private index this module's child reads,
/// and the question asked before it starts.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::the_private_index_or_refuse;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_preparation::{
    PreparationRequest,
    read_prepared_commit,
    run_native_commit,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::{
    CLOSING_KEYWORD_CODE,
    CLOSING_KEYWORD_CORE,
    closing_keyword_refusal,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::global_layout;
/// Reaching the marker a control can take the private index away at,
/// before Git's own read of it.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_pruned::reach_service_phase;
use crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::take_or_create_shadow;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
/// The phases a commit reaches,
/// which the service's own marker helper numbers.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What the scratch repository's `git commit` made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitBuilt {
    /// The commit,
    /// already in the real object store.
    pub commit: String,
    /// Its parents in order.
    pub parents: Vec<String>,
    /// Its message as stored:
    /// what the person typed,
    /// after Git's clean-up.
    pub message: String,
    /// The finished shadow the service drew ahead of this commit,
    /// which Git built the commit in,
    /// and nothing when the shadow is the commit's own.
    /// The request names it so the service removes it once that request's landing is over.
    pub drawn: Option<PathBuf>,
}

/// What:
///  Where the first blank line of a stored commit starts,
/// nothing when there is none.
/// Why:
///  The header block of a stored commit ends at it and the message follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raw.indexOf('\n\n')
/// ```
fn blank_line_at(raw: &[u8]) -> Option<usize> {
    for (at, window) in raw.windows(2).enumerate() {
        if window == b"\n\n" {
            return Some(at);
        }
    }
    return None;
}

/// What:
///  The parent a header line names,
/// nothing for any other line.
/// Why:
///  `parents_of` lists the parents of a stored commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parentOfLine = (line: string) => line.startsWith('parent ') ? line.slice(7) : undefined;
/// ```
fn parent_of_line(line: &str) -> Option<String> {
    return line.strip_prefix("parent ").map(str::to_string);
}

/// The message after the header block of a stored commit.
pub fn message_of(raw: &[u8]) -> String {
    // The message starts after the first blank line; a stored commit without one has none.
    let start: usize = match blank_line_at(raw) {
        Some(at) => at + 2,
        None => raw.len(),
    };
    return String::from_utf8_lossy(&raw[start..]).into_owned();
}

/// Everything the build needs from the preparation that settled the private index.
pub struct BuildInput<'a> {
    /// How to run the real Git.
    pub context: &'a GitContext,
    /// The directory the command was given in.
    pub cwd: &'a Path,
    /// The invocation capture:
    /// the branch,
    /// the base,
    /// the object directory.
    pub capture: &'a InvocationCapture,
    /// The commit's own scratch directory,
    /// which holds the scratch repository and is removed with it.
    pub scratch: &'a Path,
    /// The private index the policies settled.
    pub commit_index: &'a Path,
    /// The arguments after the policies' fixed transforms,
    /// global options included.
    pub arguments: &'a [OsString],
    /// The positional pathspecs of the command line,
    /// which the private index already holds,
    /// each with its own bytes.
    pub pathspecs: &'a [OsString],
    /// Whether the line commits named paths or the index.
    pub mode: TransactionMode,
    /// Whether `-a` staged tracked changes into the private index.
    pub staged_all: bool,
    /// Whether the private index already holds a selection made with `--include`,
    /// `--patch` or `--interactive`,
    /// so that Git is not given those options again.
    pub selected_privately: bool,
    /// The build phase's clock,
    /// which the shadow's creation and Git's build name their stretches under.
    pub clock: &'a mut BuildPartClock,
    /// Where the service of this worktree listens,
    /// which the commit asks for a finished shadow before it builds anything.
    pub service: &'a crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind,
    /// Where the drawn shadow this commit was handed is put,
    /// so the value that renews and releases it outlives the build:
    /// a commit in an editor holds it for as long as the person leaves the editor open.
    pub handed: &'a mut Option<crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::HandedShadow>,
}

/// The parents named by a stored commit's header block.
pub fn parents_of(raw: &[u8]) -> Vec<String> {
    let header_end: usize = blank_line_at(raw).unwrap_or(raw.len());
    return String::from_utf8_lossy(&raw[..header_end])
        .lines()
        .filter_map(parent_of_line)
        .collect();
}

/// What:
///  The kept global options and the commit options of the arguments,
/// with the pathspecs and the selection options the private index already holds removed.
/// Why:
///   Real `git commit` must commit the private index as it stands,
/// so it is given neither the paths nor `-a`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// privateInvocation({ arguments, pathspecs, mode, stagedAll })
/// ```
pub fn private_invocation(
    arguments: &[OsString],
    pathspecs: &[OsString],
    mode: TransactionMode,
    staged_all: bool,
    selected_privately: bool,
) -> (Vec<OsString>, Vec<OsString>) {
    let private_args: Vec<OsString> =
        resolve_private_commit_args(arguments, pathspecs, mode, selected_privately);
    let index: usize = global_layout(private_args.as_slice()).prefix_len;
    let (globals, commit_args): (Vec<OsString>, Vec<OsString>) =
        split_commit_invocation(private_args.as_slice(), index);
    return if staged_all {
        (globals, without_all_flag(commit_args.as_slice()))
    } else {
        (globals, commit_args)
    };
}

/// What:
///  Runs real `git commit` against the scratch repository and reads the commit it made.
/// Why:
///   Git's own output,
/// editor and signer reach the person's terminal as they would from a plain `git commit`;
/// a nonzero status of Git is the command's status and nothing lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildWithGit(input)
/// ```
///
/// # Errors
///
/// `TransactionStop::NativeExit` with Git's status when Git declined or was aborted (an empty message,
/// an editor that failed,
/// a signer that failed);
/// `TransactionStop::Message` when Git could not be started;
/// `TransactionStop::Failed` when the private index went before Git's own read of it.
pub fn build_with_git(input: &mut BuildInput<'_>) -> Result<GitBuilt, TransactionStop> {
    // What: The path each attempt builds in, which a rebuild may have to take again.
    // Why:  A removal of the first attempt's tree that has not finished keeps the name it was given,
    //       so the attempt that follows is handed the name only once it is free (`private_scratch_places.rs`,
    //       `the_path_the_next_attempt_may_use`).
    let mut own_shadow: PathBuf = input.scratch.join("shadow");
    // Named paths while another session's merge, cherry-pick or revert is unfinished: real Git refuses that as a partial commit,
    //  and a commit never fails for another session's unfinished work, so the scratch repository holds none of that state and
    //  builds an ordinary commit of the paths; the worktree's state stays for its owner to conclude on the new head.
    let git_dir: &Path = input.capture.layout.git_dir.as_path();
    let mut has_conclusion_state: bool = false;
    for name in ["MERGE_HEAD", "CHERRY_PICK_HEAD"] {
        if git_dir.join(name).exists() {
            has_conclusion_state = true;
            break;
        }
    }
    let carry_conclusion: bool =
        !(input.mode == TransactionMode::ExplicitPath && has_conclusion_state);
    // The facts the shadow was made from, which the recovery asks about a tree before it trusts or leaves it.
    let template: crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate::of(
            input.context,
            &input.capture.layout,
        )?;
    // The wrapper adds no option of its own to the person's command line: Git prints what it prints, and `--quiet` reaches it only
    //  when the person typed it.
    let (globals, commit_args): (Vec<OsString>, Vec<OsString>) = private_invocation(
        input.arguments,
        input.pathspecs,
        input.mode,
        input.staged_all,
        input.selected_privately,
    );
    let mut attempt: usize = 0;
    loop {
        attempt += 1;
        // What: A second build starts from a tree of its own and from the index this command was given.
        // Why:  The first attempt's tree has the ref store and the conclusion copies it wrote,
        //       and writing them again into the same tree fails on the wrapper's own files ("File exists");
        //       a tree of its own is what the commit's scratch name gives every attempt of a command,
        //       and the code that takes or makes one is the same code the first attempt ran.
        if attempt > 1 {
            // What: The first attempt's shadow and conclusion copies are moved aside in one step each, and only what was moved
            //       aside is removed, bounded.
            // Why:  A removal that outlived its ceiling goes on deleting on its own thread with its claim on the tree it was
            //       given; writing this attempt's files into that same path would put them where the old removal is about to
            //       arrive, and the commit would fail for the wrapper's own cleanup.
            //       The rename frees the name whatever the old removal goes on doing, so this attempt builds elsewhere in effect
            //       and the type says so: nothing comes back here unless the next attempt may write there.
            let Some(freed_shadow): Option<PathBuf> =
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::the_path_the_next_attempt_may_use(
                    own_shadow.clone(),
                    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::SCRATCH_REMOVAL_CEILING,
                )
            else {
                return Err(TransactionStop::Message(format!(
                    "what the first attempt left at {} cannot be moved aside and its removal has not finished, so nothing was committed and nothing landed",
                    own_shadow.display()
                )));
            };
            own_shadow = freed_shadow;
            // The conclusion copies the first attempt made are made again from the real repository's state, which this
            //  command's captures leave as it was.
            let copies: PathBuf = input.scratch.join(
                crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::CONCLUSION_COPY_DIRECTORY,
            );
            let Some(_freed_copies): Option<PathBuf> =
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::the_path_the_next_attempt_may_use(
                    copies.clone(),
                    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::SCRATCH_REMOVAL_CEILING,
                )
            else {
                return Err(TransactionStop::Message(format!(
                    "what the first attempt left at {} cannot be moved aside and its removal has not finished, so nothing was committed and nothing landed",
                    copies.display()
                )));
            };
        }
        // The creation names each of its own stretches, so the shadow is named here only as the surface they run on.
        let tree: crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::ShadowTree = take_or_create_shadow(
            input.context,
            input.cwd,
            input.capture,
            own_shadow.as_path(),
            input.scratch,
            carry_conclusion,
            input.clock,
            input.service,
        )?;
        let shadow: PathBuf = tree.path.clone();
        let mut drawn: Option<PathBuf> = None;
        if let Some(handed) = tree.handed.as_ref() {
            drawn = Some(handed.path().to_path_buf());
        }
        *input.handed = tree.handed;
        // What: A control may hold the commit at this instant, with its shadow built and Git not yet run in it
        //       (`phase_markers_for_crash_tests.rs`, `Phase::ShadowBuilt`).
        // Why:  A tree that goes now is the one loss only a second build answers, and no other instant lets a control place it.
        //       Nothing arms this marker in a run.
        reach_service_phase(Phase::ShadowBuilt)?;
        let request: PreparationRequest<'_> = PreparationRequest {
            capture: input.capture,
            shadow: shadow.as_path(),
            commit_index: input.commit_index,
            scratch: input.scratch,
            global_args: globals.as_slice(),
            commit_args: commit_args.as_slice(),
            object_directory: Some(input.capture.layout.object_directory.as_path()),
        };
        // What: A shadow that has gone before Git is asked to build in it is one Git is not asked to build in at all.
        // Why:  The tree is the wrapper's own cache and never the person's failure:
        //  a commit builds once more in another tree, and no line of Git's about a tree that went is the person's to read.
        if !crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::the_shadow_holds_what_a_build_needs(
            shadow.as_path(),
            &template,
            &input.capture.base,
        ) {
            crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::note_build_part(
                SHADOW_WENT_PART,
                std::time::Duration::ZERO,
                std::time::Duration::ZERO,
            );
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "serviceNative",
                format!(
                    "the shadow {} went before Git was asked to build in it, so this commit builds in a new tree",
                    shadow.display()
                )
                .as_str(),
            );
            if attempt == 1 {
                *input.handed = None;
                continue;
            }
            return Err(TransactionStop::Message(format!(
                "the shadow {} went before Git was asked to build in it",
                shadow.display()
            )));
        }
        // A test removes the private index here, between the shadow's creation and Git's own read of that copy.
        reach_service_phase(Phase::ServiceBuildStart)?;
        // What: The private index this child is about to read, asked where that read starts.
        //  Why: real `git commit` opens the file `GIT_INDEX_FILE` names itself, and a copy that is gone when it starts reads
        //  as an index with nothing staged, so the commit would land a tree without the paths the index held
        //  (`commit_index_listings.rs`, `the_private_index_or_refuse`).
        the_private_index_or_refuse(input.commit_index)?;
        input.clock.next("client build");
        let status: i32 = match run_native_commit(input.context, input.cwd, &request) {
            Ok(code) => code,
            Err(error) => return Err(TransactionStop::Message(error.to_string())),
        };
        if status != 0 {
            // What: A build that failed in a tree that is gone is made once more in another tree, and the commit lands.
            // Why:  The tree is the wrapper's own cache, and a commit may not end with a nonzero status for a tree that went
            //       under it for a cause no sweep explains (`SPEC.md`, "Merges and commits never fail"). A second build in a
            //       fresh tree is the commit's own work again and its own ceilings bound it; a third would be a commit that
            //       could not end, so this is one more and no more.
            if attempt == 1
                && !crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::the_shadow_holds_what_a_build_needs(
                    shadow.as_path(),
                    &template,
                    &input.capture.base,
                )
            {
                crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::note_build_part(
                    SHADOW_WENT_PART,
                    std::time::Duration::ZERO,
                    std::time::Duration::ZERO,
                );
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "serviceNative",
                    format!(
                        "the shadow {} went while Git built in it, so this commit builds in a new tree",
                        shadow.display()
                    )
                    .as_str(),
                );
                // The value that held the tree goes with this attempt, and the next attempt takes or makes another.
                *input.handed = None;
                continue;
            }
            return Err(TransactionStop::NativeExit(status));
        }
        input.clock.next("commit read back");
        // What: A control may hold the commit at this instant, with Git's commit in the shadow and the commit not yet read out
        //       of it (`phase_markers_for_crash_tests.rs`, `Phase::ShadowReadable`).
        // Why:  A tree that goes now takes the ref that names the commit Git made, so the read-back can only answer with its
        //       failure; no other instant lets a control place that loss. Nothing arms this marker in a run.
        reach_service_phase(Phase::ShadowReadable)?;
        let prepared = match read_prepared_commit(input.context, shadow.as_path()) {
            Ok(prepared) => prepared,
            Err(error) => {
                // What: A read-back that failed in a tree that is gone is made once more in another tree, and the commit lands.
                // Why:  Git may have made its commit and this read is the only place that would name it, because the tree it was
                //       written in held the ref that pointed at it. The object it wrote is in the real repository and nothing
                //       points at it, so a collection takes it later; the commit that lands is made again, which means the same
                //       command line again, an editor and a signer asked a second time among it.
                //       A read-back whose tree is still there failed for the repository's or the volume's reason and is the
                //       commit's to report (`SPEC.md`, "Merges and commits never fail").
                if attempt == 1
                    && !crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::the_shadow_holds_what_a_build_needs(
                        shadow.as_path(),
                        &template,
                        &input.capture.base,
                    )
                {
                    crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::note_build_part(
                        SHADOW_WENT_PART,
                        std::time::Duration::ZERO,
                        std::time::Duration::ZERO,
                    );
                    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                        "serviceNative",
                        format!(
                            "the shadow {} went before the commit it built could be read back ({error}), so this commit builds in a new tree",
                            shadow.display()
                        )
                        .as_str(),
                    );
                    *input.handed = None;
                    continue;
                }
                return Err(error.into());
            }
        };
        // What: The message Git just built, including an editor's text or a file's text, is read before it is handed to the service.
        // Why:  A closing word before an issue reference would close that issue when the commit reaches the default branch,
        //       and the message must be refused whichever route produced it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (closingKeywordRefusal(built.message)) throw new CoreFinding(closingKeywordRefusal(built.message));
        // ```
        let message: String = message_of(prepared.raw.as_slice());
        // The rule answers with a sentence when the message carries a closing word before an issue reference.
        if let Some(sentence) = closing_keyword_refusal(message.as_bytes()) {
            return Err(TransactionStop::CoreFinding {
                core_id: CLOSING_KEYWORD_CORE,
                code: CLOSING_KEYWORD_CODE,
                message: sentence,
            });
        }
        return Ok(GitBuilt {
            parents: parents_of(prepared.raw.as_slice()),
            message,
            commit: prepared.oid,
            drawn,
        });
    }
}

/// The name a commit's own timing record carries when the shadow it built in went and it built again:
///  a fixed name and never a path,
///  because a build part holds a name a person can read and nothing of a machine's own.
pub(crate) const SHADOW_WENT_PART: &str = "shadow went";

/// Controls for building with Git stay out of the release executable.
#[cfg(test)]
#[path = "service_native_tests.rs"]
mod tests;
