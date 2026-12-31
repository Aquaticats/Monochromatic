//! What:
//!  The questions the restore asks of the stage:
//! the words of each Git run there,
//! one captured read under the new worktree's Git directory,
//! and the ignored paths the stage holds under the rules it has now.
//! Why:
//!   Every run names the stage directory itself,
//! so none can run in the main checkout,
//! and the ignored paths are what the restore carries through the clean and the reset.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const carried = listedIgnored({ context, target, stage }); // throws the reason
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
///  The words of the query that lists the stage's ignored paths under the stage's own rules,
/// which are the source's until the reset brings the new commit's.
/// Why:
///   `--directory` collapses a whole ignored directory into one name,
/// so a carried `node_modules` costs one entry rather than every file in it,
/// and every name ends with `/` when it is a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IGNORED_WORDS = ['ls-files', '--others', '--ignored', '--exclude-standard', '--directory', '--no-empty-directory', '-z']
/// ```
const IGNORED_WORDS: &[&str] = &[
    "ls-files",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
    "-z",
];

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
///  Two stage listings run at once as tasks of the runtime,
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

/// The untracked and ignored paths of the stage,
/// each either its list or the refusal.
type StageListings = (Result<Vec<Vec<u8>>, String>, Result<Vec<Vec<u8>>, String>);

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
///  The ignored paths one `-z` listing names.
/// Why:
///  A failed listing ends the rung with the same words for both faces.
fn ignored_paths_of(
    answer: Result<(Option<i32>, Vec<u8>), String>
) -> Result<Vec<Vec<u8>>, String> {
    let (listed, names) = answer?;
    if listed != Some(0) {
        return Err(String::from(
            "Git could not list the ignored files of the snapshot",
        ));
    }
    return Ok(names
        .split(is_nul_byte)
        .filter(is_nonempty_name)
        .map(<[u8]>::to_vec)
        .collect());
}

/// What:
///  The ignored paths of the stage,
/// listed under the rules the stage has now,
/// as the boundaries of a whole ignored directory collapse them.
/// Why:
///   The restore carries them through the clean and the reset,
/// so it must know them before either runs;
/// a query that fails ends the rung instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carried = listedIgnored({ context, target, stage }); // throws the reason
/// ```
pub(crate) fn listed_ignored(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> Result<Vec<Vec<u8>>, String> {
    return ignored_paths_of(ask(context, target, stage, IGNORED_WORDS));
}

/// The stage's untracked and ignored paths asked at the same time on the runtime.
/// When no runtime can be entered they run one after the other,
/// the untracked paths first.
pub(crate) fn listed_untracked_and_ignored(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> StageListings {
    return match run_on_runtime(listed_both_awaiting(context, target, stage)) {
        Ok(answers) => answers,
        Err(refusal) => {
            debug(
                TAG,
                format!("the two listings run one after the other, because {refusal}").as_str(),
            );
            listed_in_turn(context, target, stage)
        }
    };
}

/// What:
///  Both stage listings as one join of runtime tasks.
/// Why:
///  Each awaits its own Git child and neither waits on the other.
async fn listed_both_awaiting(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> StageListings {
    let (untracked, ignored) = tokio::join!(
        ask_awaiting(context, target, stage, UNTRACKED_WORDS),
        ask_awaiting(context, target, stage, IGNORED_WORDS)
    );
    return (untracked_paths_of(untracked), ignored_paths_of(ignored));
}

/// What:
///  The two stage listings one after the other.
/// Why:
///  A caller with no runtime asks for the untracked paths first and stops at the first failure.
fn listed_in_turn(
    context: &GitContext,
    target: &Target,
    stage: &Path,
) -> StageListings {
    let untracked: Result<Vec<Vec<u8>>, String> =
        untracked_paths_of(ask(context, target, stage, UNTRACKED_WORDS));
    if untracked.is_err() {
        return (untracked, Ok(Vec::new()));
    }
    return (untracked, listed_ignored(context, target, stage));
}
