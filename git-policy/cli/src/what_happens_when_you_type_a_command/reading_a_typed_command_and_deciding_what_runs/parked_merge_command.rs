//! What:
//!  `git monochromatic-git-policy-cli parked-merges`:
//!  the command that lists the merges parked because they conflict,
//!  and with `--take-back`,
//!  the command that takes one back so it will not land later.
//! Why:
//!  A parked merge lives on a side reference until the typed branch merges cleanly,
//!  so a person needs one place to see what is parked and one way to withdraw a merge they no longer want.
//!  Taking one back removes its record and its side reference and leaves the branch,
//!  the index and every file as they were.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = planParkedMerges(takeBack, globalArguments, environment, inputs);
//! ```

/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::child_environment_overlay;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_checked_awaiting;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    list_merge_intents,
    parse_merge_intent,
    remove_merge_intent,
};
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{
    ResolvedGit,
    resolve_real_git,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_repository_selection::{
    Selection,
    status_git_dir,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    failure,
    with_leading_notice,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A ref name as a person reads it,
///  `feature` rather than `refs/heads/feature`.
/// Why:
///  The listing and the take-back selector name a branch the way a person typed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const short = (reference: string) => reference.replace(/^refs\/(heads|tags|remotes)\//, '');
/// ```
fn short_name(reference: &str) -> String {
    for prefix in ["refs/heads/", "refs/tags/", "refs/remotes/"] {
        if let Some(rest) = reference.strip_prefix(prefix) {
            return String::from(rest);
        }
    }
    return String::from(reference);
}

/// What:
///  The heading of a listing with this many parked merges.
/// Why:
///  The count is the first thing a person reads,
///  and no parked merge is said in words rather than as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heading = (count) => count === 0 ? 'No merge is parked.\n' : count === 1 ? '1 parked merge.\n' : `${count} parked merges.\n`;
/// ```
fn heading(count: usize) -> String {
    if count == 0 {
        return String::from("No merge is parked.\n");
    }
    if count == 1 {
        return String::from("1 parked merge.\n");
    }
    return format!("{count} parked merges.\n");
}

/// What:
///  The lines one parked merge prints in the listing.
/// Why:
///  The branch,
///  the target,
///  the files in conflict and the side reference are what a person needs
///  to know what is parked and which merge to take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesOf = (intent) => `${intent.sideRef} keeps the merge of ...`;
/// ```
fn lines_of(intent: &MergeIntent) -> String {
    let side_ref: &str = intent.side_ref.as_deref().unwrap_or("its side ref");
    let typed: String = short_name(intent.typed_ref.as_deref().unwrap_or("the typed branch"));
    let target: String = match intent.target_ref.as_deref() {
        Some(found) => short_name(found),
        None => String::from("HEAD"),
    };
    let mut paths: Vec<String> = Vec::new();
    if let Some(conflicts) = &intent.conflict_paths {
        for path in conflicts {
            paths.push(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text(
                    path.as_slice(),
                ),
            );
        }
    }
    return format!(
        "{side_ref} keeps the merge of {typed} into {target}\n  conflicts: {paths}\n  merge commit {commit}\n",
        paths = paths.join(", "),
        commit = intent.new_oid
    );
}

/// What:
///  The line that says how to take a parked merge back.
/// Why:
///  A listing that shows what is parked also says the one command that withdraws one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closing = 'Take one back with `git monochromatic-git-policy-cli parked-merges --take-back <side reference or typed branch>`.\n';
/// ```
fn closing() -> String {
    return String::from(
        "Take one back with `git monochromatic-git-policy-cli parked-merges --take-back <side reference or typed branch>`.\n",
    );
}

/// What:
///  Whether a selector names this parked merge by side reference,
///  full typed ref or short typed branch.
/// Why:
///  A person may copy the side reference from the listing or type the branch they merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const matches = (selector, intent) => intent.sideRef === selector || intent.typedRef === selector || short(intent.typedRef) === selector;
/// ```
fn matches_selector(
    selector: &str,
    intent: &MergeIntent,
) -> bool {
    if intent.side_ref.as_deref() == Some(selector) {
        return true;
    }
    let Some(typed) = intent.typed_ref.as_deref() else {
        return false;
    };
    return typed == selector || short_name(typed) == selector;
}

/// What:
///  Drop one side reference with Git and answer any failure as text.
/// Why:
///  Taking a parked merge back removes the ref that kept its commit,
///  and Git is the one that deletes a ref.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dropSideRef(context, root, sideRef) { await runGitChecked(context, ['update-ref', '--no-deref', '-d', sideRef]); }
/// ```
async fn drop_side_ref(
    context: &GitContext,
    root: &Path,
    side_ref: &str,
) -> Result<(), String> {
    let request: GitRequest = GitRequest::new(root, &["update-ref", "--no-deref", "-d", side_ref]);
    return match run_git_checked_awaiting(context, &request).await {
        Ok(_dropped) => Ok(()),
        Err(error) => Err(error.to_string()),
    };
}

/// What:
///  The action of `git monochromatic-git-policy-cli parked-merges [--take-back <selector>]`.
/// Why:
///  The command lists what is parked,
///  and with a selector it withdraws one parked merge and says what it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const action = planParkedMerges(takeBack, globalArguments, environment, inputs);
/// ```
pub(crate) fn plan_parked_merges(
    take_back: Option<String>,
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
) -> Action {
    let ResolvedGit {
        path: real_git,
        notice,
    }: ResolvedGit = match resolve_real_git(inputs) {
        Ok(found) => found,
        Err(error) => return failure(error.to_string().as_str()),
    };
    let git_dir: PathBuf =
        match status_git_dir(global_arguments, environment, Some(real_git.as_path())) {
            Selection::Found(found) => found,
            Selection::Outside => {
                return failure("there is no repository here, so no merge is parked here");
            }
            Selection::Unresolved(reason) => {
                return failure(
                    format!("this command cannot tell which repository it runs in: {reason}")
                        .as_str(),
                );
            }
        };
    let common_dir: PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_pass::common_directory_of_this_repository(
            git_dir.as_path(),
        );
    let records: Vec<PathBuf> = match list_merge_intents(git_dir.as_path()) {
        Ok(found) => found,
        Err(error) => return failure(error.0.as_str()),
    };
    let mut parked: Vec<(PathBuf, MergeIntent)> = Vec::new();
    for record in records {
        let bytes: Vec<u8> = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return failure(
                    format!(
                        "the merge record {} could not be read: {error}",
                        record.display()
                    )
                    .as_str(),
                );
            }
        };
        let Some(intent) = parse_merge_intent(bytes.as_slice()) else {
            return failure(format!("the merge record {} is malformed", record.display()).as_str());
        };
        if intent.conflict_paths.is_some() {
            parked.push((record, intent));
        }
    }
    let action: Action = match take_back {
        None => {
            let mut text: String = heading(parked.len());
            for (_, intent) in &parked {
                text.push_str(lines_of(intent).as_str());
            }
            text.push_str(closing().as_str());
            Action::Exit {
                code: 0,
                stdout: text,
                stderr: String::new(),
            }
        }
        Some(selector) => {
            let mut found: Vec<&(PathBuf, MergeIntent)> = Vec::new();
            for entry in &parked {
                if matches_selector(selector.as_str(), &entry.1) {
                    found.push(entry);
                }
            }
            if found.is_empty() {
                failure(
                    format!(
                        "no parked merge matches {selector}; run `git monochromatic-git-policy-cli parked-merges` to see what is parked"
                    )
                    .as_str(),
                )
            } else if found.len() > 1 {
                let mut refs: Vec<String> = Vec::new();
                for entry in &found {
                    refs.push(String::from(
                        entry
                            .1
                            .side_ref
                            .as_deref()
                            .unwrap_or("a merge with no side reference"),
                    ));
                }
                failure(
                    format!(
                        "{selector} matches more than one parked merge ({}); name one by its side reference",
                        refs.join(", ")
                    )
                    .as_str(),
                )
            } else {
                let (record, intent) = found[0];
                let context: GitContext = GitContext {
                    overlay: child_environment_overlay(environment, real_git.as_path()),
                    real_git,
                    global_prefix: global_arguments.to_vec(),
                    common_dir: Some(common_dir),
                    step_record: CurrentStepRecord::nothing(),
                };
                let mut dropped: Result<(), String> = Ok(());
                if let Some(side_ref) = intent.side_ref.as_deref() {
                    dropped = match run_on_runtime(drop_side_ref(
                        &context,
                        intent.repository_root.as_path(),
                        side_ref,
                    )) {
                        Ok(answered) => answered,
                        Err(refusal) => Err(format!(
                            "this command has no runtime to ask Git on: {refusal}"
                        )),
                    };
                }
                match dropped {
                    Err(reason) => failure(
                        format!(
                            "the parked merge could not be taken back because its side reference could not be removed: {reason}"
                        )
                        .as_str(),
                    ),
                    Ok(()) => match remove_merge_intent(record.as_path()) {
                        Err(error) => failure(
                            format!(
                                "the side reference was removed, and the parked merge's record could not be removed: {error}"
                            )
                            .as_str(),
                        ),
                        Ok(()) => {
                            let typed: String = short_name(
                                intent.typed_ref.as_deref().unwrap_or("the typed branch"),
                            );
                            let target: String = match intent.target_ref.as_deref() {
                                Some(reference) => short_name(reference),
                                None => String::from("HEAD"),
                            };
                            let side: &str = intent.side_ref.as_deref().unwrap_or("its side ref");
                            let text: String = format!(
                                "monochromatic-git-policy-cli: took back the parked merge of {typed} into {target}; it will not land later. {target}, its files and its index are as they were, and the side reference {side} is gone.\n"
                            );
                            Action::Exit {
                                code: 0,
                                stdout: String::new(),
                                stderr: text,
                            }
                        }
                    },
                }
            }
        }
    };
    return match notice.as_deref() {
        Some(line) => with_leading_notice(action, Some(line)),
        None => action,
    };
}
