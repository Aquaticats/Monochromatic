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
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_report::conflict_finding;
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
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::resolve_tree;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::{
    AttributeProbe,
    attribute_tree_variables,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Compute the merge from objects and return its tree and the files the word pass merged,
/// or refuse a conflict.
/// Why:
///   `merge-tree --write-tree` exits 1 for a conflicted merge and prints the tree with the conflicted files' stages;
/// nothing is written to the worktree or the index.
/// The conflicts get the word-level second pass,
/// and the merge continues only when every conflicted file resolved;
/// otherwise it is refused as before,
/// naming the paths.
/// The attributes of the first side's tip apply to the merge itself,
/// and the tree the merge produced to the second pass,
/// because no worktree is read.
/// A conflict with a clean index is not computed here at all:
/// native Git writes the markers for the person,
/// and the second pass then runs on the stopped merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function mergeTree({ session, shape, ends, places, repository, stagedWork, carrying }): Promise<{ tree: string; merged: Merged[] }>;
/// ```
pub fn merge_tree(
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
    places: (&Path, &Path, &[(OsString, OsString)]),
    repository: &[OsString],
    staged_work: bool,
    carrying: bool,
    main_checkout: bool,
) -> Result<(String, Vec<Merged>), Bail> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(merge_tree_awaiting(
        session,
        shape,
        ends,
        places,
        repository,
        staged_work,
        carrying,
        main_checkout,
    )) {
        Ok(Err(Bail::Conflict(tree, conflicts))) => {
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
            Err(refused(1, line))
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
/// const { tree, merged } = await mergeTreeOnTheRuntime({ session, shape, ends, places, repository, stagedWork });
/// ```
pub async fn merge_tree_awaiting(
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
    places: (&Path, &Path, &[(OsString, OsString)]),
    repository: &[OsString],
    staged_work: bool,
    carrying: bool,
    main_checkout: bool,
) -> Result<(String, Vec<Merged>), Bail> {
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
        //  runs here and a conflict no resolution settles is refused with the paths named and nothing changed.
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
            if !staged_work && !carrying && !main_checkout {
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
            if let Some(resolved) = resolve_tree(
                &top_runner,
                common_dir,
                tree.as_str(),
                conflicts.as_slice(),
                &probe,
            )
            .await
            {
                return Ok((resolved.tree, resolved.merged));
            }
            if main_checkout {
                let mut conflict_paths: Vec<Vec<u8>> = Vec::with_capacity(conflicts.len());
                for conflict in &conflicts {
                    conflict_paths.push(conflict.path.clone());
                }
                return Err(Bail::Conflict(tree, conflict_paths));
            }
            let mut paths: Vec<String> = Vec::new();
            for conflict in &conflicts {
                paths.push(path_message_text(conflict.path.as_slice()));
            }
            return Err(refused(2, conflict_finding(reference, paths.as_slice())));
        }
        _ => {
            return Err(Bail::from(format!(
                "git merge-tree failed: {}",
                String::from_utf8_lossy(&merged.stderr).trim()
            )));
        }
    }
}
