//! What:
//!  The questions the restore asks of the stage:
//! the words of each Git run there,
//! one captured read under the new worktree's Git directory,
//! the untracked paths the clean removes,
//! the ignored paths the stage holds under the rules it has now,
//! and whether the index equals the commit and no tracked file differs from the index.
//! Why:
//!   Every run names the stage directory itself,
//! so none can run in the main checkout,
//! the ignored paths are what the restore carries through the clean and the reset,
//! and one status run answers the ignored paths and the tracked-file question beside the
//! untracked list the clean already needed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const questions = stageQuestions({ context, target, stage }); // throws the reason
//! ```

// What:
//  Whether a byte is the NUL that ends each name in Git's `-z` output.
// Why:
//   The untracked and the ignored names are split on it,
// and a path may hold any other byte.
//
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::{
    Target,
    checkout_environment,
};
use std::ffi::OsString;
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "stageListings";

/// What:
///  The words of the one status run that answers the stage's ignored paths
///  and whether the index equals the commit and no tracked file differs from the index.
/// Why:
///  `--porcelain=v2 -z` names each path without quoting and marks an ignored record `!`,
///  `--untracked-files=normal` and `--ignored=matching` name ignored paths as Git's rules match them,
///  `--no-renames` keeps every changed tracked entry one path,
///  `--ignore-submodules=untracked` answers the worktree against the index as `git diff-files` does,
///  and `--no-optional-locks` keeps Git from writing the stage's index while reading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGE_STATUS_WORDS = ['--no-optional-locks', 'status', '--porcelain=v2', '--branch', '-z', '--no-renames', '--untracked-files=normal', '--ignored=matching', '--ignore-submodules=untracked'];
/// ```
const STAGE_STATUS_WORDS: &[&str] = &[
    "--no-optional-locks",
    "status",
    "--porcelain=v2",
    "--branch",
    "-z",
    "--no-renames",
    "--untracked-files=normal",
    "--ignored=matching",
    "--ignore-submodules=untracked",
];

/// What:
///  The stage's untracked paths,
///  ignored paths and tracked-file answer.
/// Why:
///  The restore asks all three before the clean,
/// and one value carries them to the steps that use each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StageQuestions = { untracked: string[]; ignored: string[]; trackedAgrees: boolean };
/// ```
pub(crate) struct StageQuestions {
    /// What:
    /// the untracked paths with a whole directory collapsed and its trailing slash removed.
    /// Why:
    /// the clean removes these and the comparison records their absence.
    pub(crate) untracked: Vec<Vec<u8>>,
    /// What:
    /// the ignored paths as status names them,
    /// a directory with its trailing slash.
    /// Why:
    /// the restore carries these through the clean and the reset.
    pub(crate) ignored: Vec<Vec<u8>>,
    /// What:
    /// whether the index equals the commit and no tracked file differs from the index.
    /// Why:
    /// the reset is left out only when both hold.
    pub(crate) tracked_agrees: bool,
}

/// What:
///  Whether a name split out of `-z` output holds anything.
/// Why:
///   The output ends with a NUL,
/// so the split leaves an empty last piece that names no path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.length > 0
/// ```
pub(super) fn is_nonempty_name(name: &&[u8]) -> bool {
    return !name.is_empty();
}

/// What:
///  The words of a Git run in the stage:
/// `-C <stage>` and then `words`.
/// Why:
///   Every run of the restore names the stage directory itself,
/// so none can run in the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['-C', stage, ...words]
/// ```
pub(super) fn arguments_in_stage(
    stage: &Path,
    words: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![OsString::from("-C"), stage.as_os_str().to_os_string()];
    arguments.extend(words.iter().copied().map(OsString::from));
    return arguments;
}

/// What:
///  The request one stage read runs.
/// Why:
///  Every face runs the same request,
///  whose index is named in the request itself and the environment,
///  so the in-process readers and the started Git agree on the private index.
fn request_for_arguments(
    target: &Target,
    work_tree: &Path,
    arguments: &[OsString],
) -> GitRequest {
    return GitRequest {
        cwd: work_tree.to_path_buf(),
        arguments: arguments.to_vec(),
        without_prefix: true,
        index: target.index.clone(),
        environment: checkout_environment(target.admin.as_path(), work_tree),
        ..GitRequest::default()
    };
}

/// What:
///  The request one stage read runs,
///  its words borrowed as text.
/// Why:
///  The common face keeps its call sites short,
///  while a path may be any bytes and needs an owned argument.
fn request_for(
    target: &Target,
    work_tree: &Path,
    arguments: &[&str],
) -> GitRequest {
    let owned: Vec<OsString> = arguments.iter().copied().map(OsString::from).collect();
    return request_for_arguments(target, work_tree, owned.as_slice());
}

/// What:
///  The code and output of one stage Git start,
///  or the reason it could not start,
///  with its words already shown.
/// Why:
///  Every face words a failed start the same way,
///  and the face holding owned arguments shows their bytes without a second rule.
fn answer_of_shown(
    shown: &str,
    outcome: std::io::Result<GitOutput>,
) -> Result<(Option<i32>, Vec<u8>), String> {
    let output: GitOutput = match outcome {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!("`git {shown}` could not start ({error})"));
        }
    };
    return Ok((output.code, output.stdout));
}

/// What:
///  The code and output of one stage Git start,
///  or the reason it could not start.
/// Why:
///  Both faces word a failed start the same way.
fn answer_of(
    arguments: &[&str],
    outcome: std::io::Result<GitOutput>,
) -> Result<(Option<i32>, Vec<u8>), String> {
    return answer_of_shown(arguments.join(" ").as_str(), outcome);
}

/// What:
///  The words of owned stage arguments as display text.
/// Why:
///  A refusal names the command it could not start,
///  and a path that is not text is shown lossily the way diagnostics show it.
fn shown_arguments(arguments: &[OsString]) -> String {
    let mut shown: String = String::new();
    for word in arguments {
        if !shown.is_empty() {
            shown.push(' ');
        }
        shown.push_str(word.to_string_lossy().as_ref());
    }
    return shown;
}

/// What:
///  Run one captured Git read in the stage under the new worktree's Git directory.
/// Why:
///   The proof reads the stage the way the restore wrote it,
/// never the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { code, stdout } = await runIn(stage, admin, ['diff-files', '--quiet']);
/// ```
pub(crate) fn ask(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    arguments: &[&str],
) -> Result<(Option<i32>, Vec<u8>), String> {
    let request: GitRequest = request_for(target, work_tree, arguments);
    return answer_of(arguments, run_git(context, &request));
}

/// What:
///  `ask` with owned arguments,
///  so a path may hold any bytes.
/// Why:
///  The proof asks Git for the filtered bytes of a path the index names,
///  and a path is bytes and not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { code, stdout } = await runIn(stage, admin, ['cat-file', '--filters', `--path=${path}`, object]);
/// ```
pub(crate) fn ask_with_arguments(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    arguments: &[OsString],
) -> Result<(Option<i32>, Vec<u8>), String> {
    let request: GitRequest = request_for_arguments(target, work_tree, arguments);
    return answer_of_shown(
        shown_arguments(arguments).as_str(),
        run_git(context, &request),
    );
}

/// What:
///  `ask` with the child awaited on the runtime.
/// Why:
///  The untracked list and the status run at once as tasks of the runtime,
///  which a synchronous start cannot do.
async fn ask_awaiting(
    context: &GitContext,
    target: &Target,
    work_tree: &Path,
    arguments: &[&str],
) -> Result<(Option<i32>, Vec<u8>), String> {
    let request: GitRequest = request_for(target, work_tree, arguments);
    return answer_of(arguments, run_git_awaiting(context, &request).await);
}

/// The words of the query that lists the untracked paths the clean removes,
/// empty folders included,
/// which `--no-empty-directory` would leave out and `git clean -d` removes.
const UNTRACKED_WORDS: &[&str] = &[
    "ls-files",
    "--others",
    "--exclude-standard",
    "--directory",
    "-z",
];

/// What:
///  The untracked paths one `-z` listing names,
///  with a whole untracked directory collapsed to its path.
/// Why:
///  Solving both faces' answer once keeps the failure words and path handling the same.
fn untracked_paths_of(
    answer: Result<(Option<i32>, Vec<u8>), String>
) -> Result<Vec<Vec<u8>>, String> {
    let (listed, names) = answer?;
    if listed != Some(0) {
        return Err(String::from(
            "Git could not list the untracked files of the snapshot",
        ));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for name in names.split(is_nul_byte).filter(is_nonempty_name) {
        let trimmed: &[u8] = name.strip_suffix(b"/").unwrap_or(name);
        if !trimmed.is_empty() {
            paths.push(trimmed.to_vec());
        }
    }
    return Ok(paths);
}

/// What:
///  Read one status answer into the stage's ignored paths and tracked-file answer.
/// Why:
///  The status record's first byte says which kind of path it names,
///  and both parsers keep one set of failure words and path handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [ignored, trackedAgrees] = statusQuestionsOf(answer);
/// ```
fn status_questions_of(
    answer: Result<(Option<i32>, Vec<u8>), String>,
    target_commit: &str,
) -> Result<(Vec<Vec<u8>>, bool), String> {
    let (listed, status) = answer?;
    if listed != Some(0) {
        return Err(String::from(
            "Git could not read the status of the snapshot's ignored files",
        ));
    }
    // What: the accumulated answer starts with no ignored paths and the tracked checks agreeing.
    // Why:  a clean entry names none and a changed or unmerged entry turns the answer false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ignored: string[] = []; let trackedAgrees = true;
    // ```
    let mut ignored: Vec<Vec<u8>> = Vec::new();
    let mut tracked_agrees: bool = true;
    let mut head_matches_target: bool = false;
    for record in status.split(is_nul_byte).filter(is_nonempty_name) {
        if let Some(oid) = record.strip_prefix(b"# branch.oid ") {
            head_matches_target = oid == target_commit.as_bytes();
            continue;
        }
        if let Some(path) = record.strip_prefix(b"! ") {
            ignored.push(path.to_vec());
            continue;
        }
        if let Some(short) = record.strip_prefix(b"1 ") {
            // What: the two letters of a version 2 porcelain entry name index and worktree status.
            // Why:  either one other than `.` means a tracked entry differs from the commit or the file from index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (short[0] !== '.' || short[1] !== '.') trackedAgrees = false;
            // ```
            if short.first() != Some(&b'.') || short.get(1) != Some(&b'.') {
                tracked_agrees = false;
            }
            continue;
        }
        if record.starts_with(b"2 ") || record.starts_with(b"u ") {
            tracked_agrees = false;
        }
    }
    return Ok((ignored, tracked_agrees && head_matches_target));
}

/// What:
///  The stage's ignored paths and tracked-file answer from one status run.
/// Why:
///  The restore of a snapshot asks only these two questions,
///  and its answer that the index equals the target commit needs the status's HEAD report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [ignored, trackedAgrees] = stageStatusQuestions({ context, target, stage });
/// ```
pub(crate) fn stage_status_questions(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> Result<(Vec<Vec<u8>>, bool), String> {
    return status_questions_of(
        ask(context, target, stage, STAGE_STATUS_WORDS),
        target.commit.as_str(),
    );
}

/// What:
///  The stage's untracked paths,
///  ignored paths and tracked-file answer from one untracked listing and one status run.
/// Why:
///  The restore asks all three before the clean,
/// so one status walk answers the ignored paths and the tracked-file question;
///  a query that fails ends the rung instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = stageQuestions({ context, target, stage }); // throws the reason
/// ```
pub(crate) fn stage_questions(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> Result<StageQuestions, String> {
    let (untracked_answer, status) =
        match run_on_runtime(stage_questions_awaiting(context, target, stage)) {
            Ok(answers) => answers,
            Err(refusal) => {
                debug(
                    TAG,
                    format!("the two stage runs go one after the other, because {refusal}")
                        .as_str(),
                );
                return stage_questions_in_turn(context, target, stage);
            }
        };
    let untracked: Vec<Vec<u8>> = untracked_paths_of(untracked_answer)?;
    let (ignored, tracked_agrees): (Vec<Vec<u8>>, bool) =
        status_questions_of(status, target.commit.as_str())?;
    return Ok(StageQuestions {
        untracked,
        ignored,
        tracked_agrees,
    });
}

/// What:
///  Every untracked and ignored folder of one work tree,
///  as Git's collapsed listing names them,
///  with the trailing slash removed.
/// Why:
///  The leave-out walk starts at these folders,
///  so it never reads one that holds only tracked files;
///  the listing names ignored paths too and empty folders as well,
///  which a status with `--ignored=matching` does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = untrackedAndIgnoredFolders({ context, admin, index, workTree });
/// ```
pub(crate) fn untracked_and_ignored_folders(
    context: &GitContext,
    admin: &Path,
    index: &Path,
    work_tree: &Path,
) -> Result<Vec<Vec<u8>>, String> {
    let target: Target = Target {
        admin: admin.to_path_buf(),
        index: Some(index.to_path_buf()),
        pointer: Vec::new(),
        commit: String::new(),
        differs: false,
        line: String::new(),
    };
    let (listed, names): (Option<i32>, Vec<u8>) = ask(
        context,
        &target,
        work_tree,
        &[
            "--no-optional-locks",
            "ls-files",
            "--others",
            "--directory",
            "-z",
        ],
    )?;
    if listed != Some(0) {
        return Err(String::from(
            "Git could not list the untracked and ignored folders",
        ));
    }
    let mut folders: Vec<Vec<u8>> = Vec::new();
    for name in names.split(is_nul_byte).filter(is_nonempty_name) {
        if let Some(folder) = name.strip_suffix(b"/")
            && !folder.is_empty()
        {
            folders.push(folder.to_vec());
        }
    }
    folders.sort();
    folders.dedup();
    return Ok(folders);
}

/// What:
///  Both stage runs as one join of runtime tasks.
/// Why:
///  Each awaits its own Git child and neither waits on the other.
async fn stage_questions_awaiting(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> (
    Result<(Option<i32>, Vec<u8>), String>,
    Result<(Option<i32>, Vec<u8>), String>,
) {
    return tokio::join!(
        ask_awaiting(context, target, stage, UNTRACKED_WORDS),
        ask_awaiting(context, target, stage, STAGE_STATUS_WORDS)
    );
}

/// What:
///  The two stage runs one after the other.
/// Why:
///  A caller with no runtime asks for the untracked paths first and stops at its failure.
fn stage_questions_in_turn(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> Result<StageQuestions, String> {
    let untracked: Vec<Vec<u8>> = untracked_paths_of(ask(context, target, stage, UNTRACKED_WORDS))?;
    let (ignored, tracked_agrees): (Vec<Vec<u8>>, bool) = status_questions_of(
        ask(context, target, stage, STAGE_STATUS_WORDS),
        target.commit.as_str(),
    )?;
    return Ok(StageQuestions {
        untracked,
        ignored,
        tracked_agrees,
    });
}
