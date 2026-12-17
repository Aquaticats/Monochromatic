//! What:
//!  Creates the shadow repository of one published transaction:
//!       an empty bare repository,
//!       its config and alternates,
//!       the linked shared entries,
//!       the conclusion state,
//!       and the ref snapshot.
//! Why:
//!  The shadow is a separate repository rather than a registered worktree,
//!  so `git worktree list` never shows it and preparation creates no ref in the real repository.
//!  Its object store receives the objects native `git commit` writes,
//!  and its alternates name the real object directory,
//!  so a real `git prune` cannot delete a pending commit.
//!  The private files it makes and the facts it is made from are in sibling modules,
//!  re-exported here under the paths they had,
//!  and the checks and parts that belong to one commit alone are in `shadow_create_for_one_commit.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await createShadowRepository({ gitPath, cwd, capture, transactionId, transactionDirectory });
//! ```

/// Invocation capture.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
/// The build phase's stretches,
/// which the creation marks as it goes.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::may_be_handed_a_tree;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::{
    carry_the_commit_parts,
    conclusion_state_present,
};
/// The private parent of a shadow.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_private_storage::create_parent;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
/// The creation of everything but the commit's own parts,
/// and the failure text of one step of it.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_the_commit_free_parts::{
    create_shadow_template,
    step_failure,
};
/// Shadow path.
use crate::waits_logs_names_and_checksums_used_everywhere::naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it::shadow_git::shadow_repository_path;
/// What a tree must be for this invocation,
/// which is the question a claim and a hand-out both ask.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_member::refusal;
/// Process context and the failure of a step.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Creates the shadow repository of one published transaction.
/// Why:
///   Every step runs before any native Git command reads the shadow,
///  so the first read already sees the real config,
/// objects,
/// links and refs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepository({ gitPath, cwd, capture, transactionId, transactionDirectory });
/// ```
pub fn create_shadow_repository(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    transaction_id: &str,
    transaction_directory: &Path,
) -> Result<PathBuf, GitFailure> {
    let shadow: PathBuf =
        shadow_repository_path(capture.layout.common_dir.as_path(), transaction_id);
    // No Git child runs here, so the stretch is named for the record a commit writes.
    let mut clock: BuildPartClock = BuildPartClock::begin("shadow parent");
    step_failure(
        create_parent(shadow.as_path()),
        "creating",
        shadow.as_path(),
    )?;
    create_shadow_repository_at(
        context,
        cwd,
        capture,
        shadow.as_path(),
        transaction_directory,
        &mut clock,
    )?;
    return Ok(shadow);
}

/// What:
///  Creates a shadow repository at a given path,
/// whose parent directory exists.
/// Why:
///   The commit service builds the commits Git must build (an editor,
/// a signature) in a scratch repository inside its own scratch directory,
/// away from the registry directory that recovery scans,
/// so no other process mistakes it for a dead transaction's shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepositoryAt({ gitPath, cwd, capture, shadowPath, transactionDirectory });
/// ```
pub fn create_shadow_repository_at(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    clock: &mut BuildPartClock,
) -> Result<(), GitFailure> {
    return create_shadow_repository_carrying(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        true,
        clock,
    );
}

/// What:
///  `create_shadow_repository_at`,
/// with the merge,
/// cherry-pick and revert conclusion state of the worktree either copied into
///  the scratch repository or left out of it.
/// Why:
///   A commit of named paths while another session's merge is unfinished must build as an ordinary commit of those paths on
///  `HEAD` (real Git refuses it as a partial commit during a merge);
/// a scratch repository that holds no `MERGE_HEAD` builds exactly that,
/// and the landing then leaves the worktree's own conclusion state alone because the scratch repository never held it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepositoryCarrying({ gitPath, cwd, capture, shadowPath, transactionDirectory, carryConclusion });
/// ```
pub fn create_shadow_repository_carrying(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
) -> Result<(), GitFailure> {
    let template: ShadowTemplate = ShadowTemplate::of(context, &capture.layout)?;
    create_shadow_template(context, &template, shadow, clock)?;
    return carry_the_commit_parts(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        carry_conclusion,
        clock,
    );
}

/// What:
///  The shadow one commit was given,
///  and the finished one the service drew ahead of it when that is where it came from.
/// Why:
///   A drawn tree is used where it stands and is not the commit's own,
///  so the value that keeps it renewed,
///  releases it,
///  and tells the request which tree to name travels with the path:
///  a caller that took the path alone would leave a tree nothing renews.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShadowTree = { path: string; handed?: HandedShadow };
/// ```
pub struct ShadowTree {
    /// Where the shadow is.
    pub path: PathBuf,
    /// The drawn tree the service handed this commit,
    /// which is renewed while the commit lives and released when the service does not take it;
    /// nothing when the shadow is inside the commit's own scratch tree.
    pub handed: Option<crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::HandedShadow>,
}

/// What:
///  The shadow of one commit:
/// a finished one the service drew ahead and handed over,
/// a finished one this invocation can use from the pool,
/// or one made here when neither is there.
/// Why:
///   The creation is about 40 calls that create a directory entry on the volume the commit already waits on:
/// ten `mkdir`,
///  two file writes and three mode changes,
/// one link per shared entry,
/// one directory for the conclusion copies,
///  and the ref store.
/// A commit that takes a finished member makes one `rename` instead,
/// and a commit the pool cannot serve makes the creation exactly as it did before
/// (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
/// "What each part of a commit's private repository is for,
/// and how many commits need it").
///   The ref store and the conclusion state are always this commit's,
/// after a claim as well as after a creation:
/// they name the branch and base of this invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await takeOrCreateShadow({ context, cwd, capture, shadow, transactionDirectory, carryConclusion, clock });
/// ```
pub fn take_or_create_shadow(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
    service: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind,
) -> Result<ShadowTree, GitFailure> {
    let template: ShadowTemplate = ShadowTemplate::of(context, &capture.layout)?;
    // What: The commit asks whether the service drew a finished shadow ahead of it, and where it is.
    // Why:  The one write a claim makes is the call that waited seconds on this volume, and the service made it before
    //       the commit asked. Every check a claim runs is still run here, on the tree the commit was handed, and a tree
    //       this invocation refuses is handed back and the commit takes the pool's member or makes its own: nothing about
    //       the question can fail a commit.
    clock.next("shadow hand-out");
    let concludes: bool =
        carry_conclusion && conclusion_state_present(capture.layout.git_dir.as_path());
    let asked: Option<(PathBuf, std::os::unix::net::UnixStream)> = match may_be_handed_a_tree(&template, concludes) {
        true => crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_shadow_hand_out::ask_for_a_drawn_shadow(
            service,
            &template,
            transaction_directory,
        ),
        false => None,
    };
    if let Some((drawn, answer)) = asked {
        // What: The tree this commit was handed, when it could take it and its question of it named nothing to refuse.
        // Why:  Everything this arm leaves behind is released by the value that held the tree, so a tree this invocation
        //       cannot use is handed back once and not twice; the connection the answer came on is kept until the tree is the
        //       commit's, so the service's claim covers every instant of the hand-over (`handle_connection`).
        if let Some(taken) = a_shadow_from_the_handed_tree(
            context,
            cwd,
            capture,
            &template,
            drawn.as_path(),
            answer,
            transaction_directory,
            carry_conclusion,
            clock,
        )? {
            return Ok(taken);
        }
    }
    clock.next("shadow pool");
    if crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::take(&template, shadow) {
        carry_the_commit_parts(
            context,
            cwd,
            capture,
            shadow,
            transaction_directory,
            carry_conclusion,
            clock,
        )?;
        return Ok(ShadowTree {
            path: shadow.to_path_buf(),
            handed: None,
        });
    }
    clock.next("shadow skeleton");
    create_shadow_template(context, &template, shadow, clock)?;
    carry_the_commit_parts(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        carry_conclusion,
        clock,
    )?;
    return Ok(ShadowTree {
        path: shadow.to_path_buf(),
        handed: None,
    });
}

/// What:
///  The commit's shadow,
///  built in the tree the service handed it,
///  or nothing when this invocation cannot use that tree,
///  or the failure of a write whose tree is still there.
/// Why:
///   The commit claims the tree before it asks anything of it,
///  so the tree a sweep finds claimed is one it leaves,
///  and a tree a sweep has taken to remove is one this commit gives up on instead of building in
///  (`tree_held_by_a_live_process.rs`).
///  Everything after the claim can lose the tree to a cause no sweep explains,
///  a person or a full drive,
///  and none of those may end the commit:
///  a failure whose tree is gone is answered with nothing,
///  so the commit takes the pool's member or makes its own tree,
///  and a failure whose tree is still there is the repository's or the volume's and is the commit's to report
///  (`SPEC.md`,
///  "Merges and commits never fail").
///  Nothing has been sent to the service when any of this happens,
///  and what was written went into a tree this command abandons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = await aShadowFromTheHandedTree({ ... }); // ShadowTree | undefined, or a failure to report
/// ```
fn a_shadow_from_the_handed_tree(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    template: &ShadowTemplate,
    drawn: &Path,
    answer: std::os::unix::net::UnixStream,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
) -> Result<Option<ShadowTree>, GitFailure> {
    let Some(held) = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::HandedShadow::hold(
        drawn.to_path_buf(),
    ) else {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "shadowDrawn",
            format!(
                "the drawn shadow {} is being removed, so this commit takes another tree",
                drawn.display()
            )
            .as_str(),
        );
        return Ok(None);
    };
    // What: The connection the answer came on closes here, and no later: the tree is this commit's from the claim above.
    // Why:  The service keeps its own claim on the tree until this end closes, so a client killed before its claim leaves a
    //       tree nobody holds, which the sweep takes a bound later; a client whose claim is taken hands the tree's keeping to
    //       itself and lets the service's go.
    drop(answer);
    // What: A control may hold the command at this instant, between its claim on the handed tree and its first write into it
    //       (`phase_markers_for_crash_tests.rs`, `Phase::ShadowHanded`).
    // Why:  A tree that goes here decides whether the commit lands in it or in a tree of its own, and no other instant of a
    //       commit can be held at that point. Nothing arms this marker in a run.
    crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_pruned::reach_service_phase(
        crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase::ShadowHanded,
    )
    .map_err(phase_marker_failure)?;
    match refusal(template, drawn) {
        Ok(None) => {}
        Ok(Some(reason)) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "shadowDrawn",
                format!("refused the drawn shadow {}: {reason}", drawn.display()).as_str(),
            );
            return Ok(None);
        }
        Err(error) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "shadowDrawn",
                format!("refused the drawn shadow {}: {error}", drawn.display()).as_str(),
            );
            return Ok(None);
        }
    }
    match carry_the_commit_parts(
        context,
        cwd,
        capture,
        drawn,
        transaction_directory,
        carry_conclusion,
        clock,
    ) {
        Ok(()) => {
            return Ok(Some(ShadowTree {
                path: drawn.to_path_buf(),
                handed: Some(held),
            }));
        }
        Err(error) => {
            // A failure whose tree still holds what this build was given is the repository's or the volume's, and it is the
            //  commit's to report; a tree that has lost an entry is one a removal reached, and the commit takes another.
            if crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::the_shadow_holds_what_a_creation_makes(
                drawn, template,
            ) {
                return Err(error);
            }
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "shadowDrawn",
                format!(
                    "the drawn shadow {} went before this commit wrote into it: {error}",
                    drawn.display()
                )
                .as_str(),
            );
            // The tree stops being this commit's here, and what is left of it goes beside the command.
            drop(held);
            return Ok(None);
        }
    }
}

/// The failure of a test-only phase marker reached between a commit's question of the handed tree and its first write.
/// Why:
///   The marker variable decides a command's whole life when it is malformed,
///  and a command that cannot reach its marker says so in the words a commit reports failures with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseMarkerFailure(error: Error): GitFailure; // new GitFailure(`...`)
/// ```
fn phase_marker_failure(
    error: crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PhaseMarkerError
) -> GitFailure {
    return GitFailure(format!(
        "the handed shadow's test-only phase marker could not be reached: {error}"
    ));
}

/// Shadow creation controls stay out of the release executable.
#[cfg(test)]
#[path = "shadow_create_tests.rs"]
mod tests;
