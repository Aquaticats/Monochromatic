//! What:
//!  The merge tree of an isolated merge:
//! the merge computed from objects alone,
//! and the word-level second pass over the conflicts it leaves.
//! Why:
//!  `merge_isolation_round.rs` computes this merge tree before anything is written,
//! and `merge_isolation_apply.rs` moves the checkout afterwards;
//! the merge that is computed from objects,
//! and the pass over its conflicts,
//!  are a file of their own that they import and that imports nothing from them.
//!  The pass awaits every Git start it makes
//! (`merge_second_pass_git_runner.rs`),
//! so the merge from objects is one entry of the runtime for a synchronous caller
//! and no entry at all for a task of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { tree, merged } = await mergeTreeOrRefuse({ session, shape, ends, places, stagedWork });
//! ```

/// Reading an environment value.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The refusal findings.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_report::{
    WhyNotStopped,
    conflict_finding,
    work_in_the_way,
};
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    refused,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::conflicts_of_merge_tree;
/// The word-level second pass over the conflicts of the merge tree,
/// and the attribute tree it reads.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    ContextRunner,
    GitReply,
    GitRunner,
    config_options,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::{
    TreePass,
    announce,
    resolve_tree_keeping_left,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::{
    AttributeProbe,
    attribute_tree_variables,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// The identifier the journal records this program's merge entries under.
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What the round already knows of the checkout,
/// which decides what becomes of a conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCheckout = { cleanForNative: boolean; mainCheckout: boolean; inTheWay: Uint8Array[]; openMerge: boolean };
/// ```
pub(crate) struct TheCheckout<'a> {
    /// Nothing is staged,
    /// no file of the merge holds work and no merge is open.
    pub(crate) clean_for_native: bool,
    /// The repository's own checkout,
    /// where a conflict is parked.
    pub(crate) main_checkout: bool,
    /// The files the merge writes that hold uncommitted work.
    pub(crate) in_the_way: &'a [Vec<u8>],
    /// A merge another command left open.
    pub(crate) open_merge: bool,
}

/// What:
///  Compute the merge from objects and return its tree and the files the word pass merged,
/// or refuse a conflict.
/// Why:
///   `merge-tree --write-tree` exits 1 for a conflicted merge and prints the tree with the conflicted files' stages;
/// nothing is written to the worktree or the index.
/// The conflicts get the word-level second pass,
/// and a merge that settles every conflict in a clean checkout goes to native Git,
/// whose worktree pass and finish judge the ending commit and keep the rerere state native Git leaves;
/// a conflict that no resolver settles in the main checkout is parked with the files the pass did settle,
/// while in a linked worktree it is left as Git leaves it.
/// The attributes of the first side's tip apply to the merge itself,
/// and the tree the merge produced to the second pass,
/// because no worktree is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function mergeTree({ session, shape, ends, places, repository, checkout }): Promise<{ tree: string; merged: Merged[] }>;
/// ```
pub(crate) fn merge_tree(
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
    places: (&Path, &Path, &[(OsString, OsString)]),
    repository: &[OsString],
    checkout: &TheCheckout<'_>,
) -> Result<(String, Vec<Merged>), Bail> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(merge_tree_awaiting(
        session,
        shape,
        ends,
        places,
        repository,
        checkout,
    )) {
        Ok(Err(Bail::Conflict(tree, conflicts, report))) => {
            let line: String = crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_park_conflict::park_a_conflict(
                session,
                shape,
                places.0,
                places.1,
                ends,
                None,
                tree.as_str(),
                conflicts.as_slice(),
            )?;
            let mut said: String = String::new();
            for one in report {
                said.push_str(one.as_str());
                said.push('\n');
            }
            said.push_str(line.as_str());
            Err(refused(1, said))
        }
        Ok(found) => found,
        Err(refusal) => Err(Bail::from(format!("{refusal}"))),
    };
}

/// What:
///  The same merge,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The second pass over the merge's conflicts is a task's work
/// (`merge_second_pass_git_runner.rs`):
/// every start it makes is awaited,
/// so the merge from objects is one entry of the runtime for a synchronous caller
/// and no entry at all for a task.
/// The steps,
/// their order and the refusal they hand back are the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { tree, merged } = await mergeTreeOnTheRuntime({ session, shape, ends, places, repository, checkout });
/// ```
pub(crate) async fn merge_tree_awaiting(
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
    places: (&Path, &Path, &[(OsString, OsString)]),
    repository: &[OsString],
    checkout: &TheCheckout<'_>,
) -> Result<(String, Vec<Merged>), Bail> {
    let clean_for_native: bool = checkout.clean_for_native;
    let main_checkout: bool = checkout.main_checkout;
    let (head, target, reference): (&str, &str, &str) = ends;
    let (common_dir, root, environment): (&Path, &Path, &[(OsString, OsString)]) = places;
    let mut arguments: Vec<&str> = vec!["merge-tree", "--write-tree", "-z", "--no-messages"];
    if shape.allow_unrelated_histories {
        arguments.push("--allow-unrelated-histories");
    }
    arguments.push(head);
    arguments.push(target);
    let probing: ContextRunner<'_> = ContextRunner {
        context: &session.context,
        cwd: Path::new("."),
        without_prefix: false,
        repository: Vec::new(),
        object_directory: None,
        environment: Vec::new(),
    };
    let variables: Vec<(OsString, OsString)> =
        environment_with_overlay(environment, session.context.overlay.as_slice());
    let probe: AttributeProbe<'_> = AttributeProbe {
        directory: root,
        global_prefix: session.context.global_prefix.as_slice(),
        variables: variables.as_slice(),
        runner: &probing,
    };
    let runner: ContextRunner<'_> = ContextRunner {
        context: &session.context,
        cwd: Path::new("."),
        without_prefix: false,
        repository: Vec::new(),
        object_directory: None,
        environment: attribute_tree_variables(head, &probe).await,
    };
    let merged: GitReply = runner.run(arguments.as_slice(), None, None).await?;
    let (tree, conflicts) = conflicts_of_merge_tree(merged.stdout.as_slice());
    match merged.code {
        Some(0) if !tree.is_empty() => return Ok((tree, Vec::new())),
        Some(0) => return Err(Bail::from(String::from("merge-tree printed no tree"))),
        // A conflict with a clean index and nothing to carry is left to native Git, which writes the markers for the person to
        //  resolve; the second pass then runs on the stopped merge in the worktree. A checkout that holds the person's own work
        //  in the paths this merge changes cannot be handed to native Git, whose merge refuses such a path outright, so the pass
        //  runs here. In the main checkout a merge whose conflicts the pass leaves parks on a side ref, with the files it settled.
        Some(1) => {
            let built = crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict::resolve_built_file_conflicts(
                session,
                root,
                environment,
                repository,
                tree.as_str(),
                conflicts.as_slice(),
            )
            .await;
            if let crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict::BuiltFilesOutcome::Resolved { tree: rebuilt_tree } = built {
                return Ok((rebuilt_tree, Vec::new()));
            }
            if clean_for_native && !main_checkout {
                return Err(Bail::Forward(None));
            }
            // The second pass runs from the top of the worktree with the person's configuration options only.
            let top_context: GitContext = GitContext {
                global_prefix: config_options(&session.context.global_prefix),
                ..session.context.clone()
            };
            // What: the pass runs at the top of the worktree, so it carries the repository the invocation named.
            // Why:  a Git directory beside its work tree is found from the top of the work tree only when it is named,
            //       and the invocation's own `--git-dir` and `-C` do not reach a start that keeps configuration options alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const topRunner = { ...runner, context: topContext, cwd: root, repository };
            // ```
            let top_runner: ContextRunner<'_> = ContextRunner {
                context: &top_context,
                cwd: root,
                repository: repository.to_vec(),
                ..runner
            };
            let pass: Option<TreePass> = resolve_tree_keeping_left(
                &top_runner,
                common_dir,
                tree.as_str(),
                conflicts.as_slice(),
                &probe,
            )
            .await;
            if let Some(found) = &pass
                && found.left.is_empty()
            {
                // A clean checkout goes to native Git, whose worktree pass and finish judge the commit and keep the rerere state.
                if clean_for_native && main_checkout {
                    return Err(Bail::Forward(None));
                }
                if let Some(resolved_tree) = &found.tree {
                    return Ok((resolved_tree.clone(), found.merged.clone()));
                }
            }
            if main_checkout {
                let (parked_tree, conflict_paths, report): (String, Vec<Vec<u8>>, Vec<String>) =
                    match &pass {
                        Some(found) => {
                            let parked: String = match &found.tree {
                                Some(resolved_tree) => resolved_tree.clone(),
                                None => tree.clone(),
                            };
                            let report: Vec<String> = if found.merged.is_empty() {
                                Vec::new()
                            } else {
                                announce(
                                    "monochromatic-git-policy-cli: ",
                                    (CLIENT_IDENTIFIER, "merge"),
                                    found.merged.as_slice(),
                                )
                            };
                            (parked, found.left.clone(), report)
                        }
                        None => {
                            let mut conflict_paths: Vec<Vec<u8>> =
                                Vec::with_capacity(conflicts.len());
                            for conflict in &conflicts {
                                conflict_paths.push(conflict.path.clone());
                            }
                            (tree.clone(), conflict_paths, Vec::new())
                        }
                    };
                return Err(Bail::Conflict(parked_tree, conflict_paths, report));
            }
            // What: A linked worktree with no file of the merge in the way and no other merge open is stopped as Git stops
            //       it, although files are staged.
            // Why:  Git itself refuses any merge beside a staged file, so the round makes the stopped merge
            //       (`merge_stopped_on_a_conflict_beside_staged_work.rs`). The second pass runs on it only where it ran
            //       here and left a conflict: a pass that settled every conflict there would commit the staged files too.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (inTheWay.length === 0 && !openMerge) throw new StopAsGitDoes(pass !== undefined);
            // ```
            if checkout.in_the_way.is_empty() && !checkout.open_merge {
                return Err(Bail::StopAsGitDoes(pass.is_some()));
            }
            let mut paths: Vec<String> = Vec::new();
            for conflict in &conflicts {
                paths.push(path_message_text(conflict.path.as_slice()));
            }
            let why: WhyNotStopped = if checkout.open_merge {
                WhyNotStopped::AnotherMergeIsOpen
            } else {
                WhyNotStopped::WorkInTheWay(
                    work_in_the_way(session, root, repository, checkout.in_the_way).await?,
                )
            };
            return Err(refused(
                2,
                conflict_finding(reference, paths.as_slice(), &why),
            ));
        }
        _ => {
            return Err(Bail::from(format!(
                "git merge-tree failed: {}",
                String::from_utf8_lossy(&merged.stderr).trim()
            )));
        }
    }
}
