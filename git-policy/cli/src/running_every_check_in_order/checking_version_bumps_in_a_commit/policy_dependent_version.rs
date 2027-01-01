//! What:
//!  The `mono/dependent-version-bump` check:
//!  the native planner over the lifecycle's prepared candidate state,
//!  and the one function that decides.
//! Why:
//!  The check keeps what the ported policy reported
//!  (`package/git-policy/cli/src/optional/repository-policy/dependent-version-bump-policy.ts`,
//!  deleted on 2026-10-13 in `642b6d72cb`):
//!  one finding per publishable dependent of a raised manifest,
//!  each with a full-content patch,
//!  on `direct-check`,
//!  `direct-fix` and a wrapped `git commit`
//!  (`doc/decision/private-npm-registry.md:158-177`,
//!  the owner's 2026-09-15 decision:
//!  a hand bump and its dependents' patch bumps land in one commit,
//!  and the worktree copies take the committed bytes while they still match `HEAD`).
//!  Every other forwarded command,
//!  `git add` above all,
//!  applies no correction and so is not planned.
//!  A dependent whose copies hold something else is named and left exactly as it is:
//!  the commit lands without it rather
//!      than failing or overwriting somebody's work.
//!  A real index that could not be listed proves none of them,
//!  so each dependent it would have proved is named with that reason
//!      instead of being taken for an index that holds nothing.
//!  The shapes it answers with are `policy_dependent_version_outcomes.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = await findDependentBumps(context); // patches applied by a direct fix
//! ```

/// The candidate and version types.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateVersion;
/// The validated commit name and its parser.
/// What:
///  `ObjectId` is a Git object name checked to be hexadecimal of the repository's length.
///  `parse_object_id` returns it,
///  or nothing when the text is not one.
/// Why:
///  `MERGE_HEAD` names the other parents of the merge this commit concludes,
///  and the planner reads those parents' trees through the object store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseObjectId, type ObjectId } from '../../../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/object_names_and_modes.ts';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    ObjectId,
    parse_object_id,
};
/// The planner's messages.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::plan_error_message;
/// The planner's view of the candidate state.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::dependent_version_lifecycle::{
    LifecycleWorkspace,
    lifecycle_workspace,
};
/// The planner's request,
///  decision and findings.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::dependent_version_policy::{
    Candidate,
    CandidateChange,
    DependentFinding,
    DependentRequest,
    find_dependent_bumps,
    should_plan,
};
/// The commit path's notes,
///  real-index listing and per-bump correction.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_commit::{
    RealIndexListing,
    added_entries,
    committed_correction,
    left_behind,
    note_of,
    noted,
};
/// What this check answers with,
/// and the step that reads one bump.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_outcomes::{
    candidate_path,
    clean,
    correction_of,
    failed,
    is_listed_change,
    plan_failure,
    planner_candidate,
    policy_finding,
};
/// The engine's failure codes.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The lifecycle's candidates and the correction a fix applies.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
    LifecycleContent,
};
/// The finding,
///  note and outcome types of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyNote,
    PolicyOutcome,
};
/// The lifecycle points.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// The facts interface that prepares candidates and locates the worktree.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The repository location the commit path names its Git reads with.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The worktree's top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// The parents a merge that is open names in `MERGE_HEAD`.
/// What:
///  `the_heads_of_the_open_merge` reads `MERGE_HEAD` from a Git directory and returns each commit name it holds.
/// Why:
///  A commit that concludes a merge judges the merge against its side parents,
///  not only against its first parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { the_heads_of_the_open_merge } from '../../../running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/merge_isolation_a_merge_that_is_open.ts';
/// ```
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::the_heads_of_the_open_merge;
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Rc<T>` is a shared,
///  read-only handle.
use std::rc::Rc;
/// What:
///  Everything one dependent-version check reads and returns.
///  `'a` names how long the borrows of the candidate state,
///  the lifecycle and the provider last;
///  `'index` is the real index's own.
/// Why:
///   One record keeps the six facts of a check together,
///  so no caller can pair a trigger with the wrong lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependentCheck = { content; lifecycle; facts; trigger; forwardsCommit; realIndex };
/// ```
pub struct DependentCheck<'a, 'index, F: RepositoryFacts> {
    /// The shared candidate state.
    pub(crate) content: &'a mut ContentState,
    /// What the lifecycle asks the candidate layer for.
    pub(crate) lifecycle: &'a LifecycleContent,
    /// The repository facts this invocation reads.
    pub facts: &'a mut F,
    /// The lifecycle point.
    pub trigger: Trigger,
    /// Whether the forwarded command is `git commit`,
    ///  which adds the dependents' manifests to itself.
    pub forwards_commit: bool,
    /// The real index a landing writes,
    ///  when this lifecycle may add a path to what it lands.
    pub real_index: Option<&'index Path>,
}

/// What:
///  Check the lifecycle's candidate state.
///  `<F: RepositoryFacts>` accepts any facts provider;
///  `&mut ContentState` lends the shared candidates and takes corrections;
///  `forwards_commit` says the forwarded command is `git commit`,
///  which adds the dependents' manifests to itself;
///  `real_index` is the real index the landing writes,
/// or nothing for a lifecycle
///       that adds no path.
/// Why:
///   See the module comment.
///  Corrections are proposed on `direct-fix` and on the commit path,
///  the two lifecycles that apply them;
///  every proposal of the pass is checked before any is recorded,
///  so a refused one leaves the pass without partial corrections.
///  A commit reports a dependent it may not add and lands without it,
///  because a commit never fails over a copy somebody is holding;
///  a listing that could not run leaves every dependent it would have proved out of the commit the same way,
///  each named with Git's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkDependentVersion(check: DependentCheck): Promise<PolicyOutcome>;
/// ```
pub fn check_dependent_version<F: RepositoryFacts>(
    check: DependentCheck<'_, '_, F>
) -> PolicyOutcome {
    let DependentCheck {
        content,
        lifecycle,
        facts,
        trigger,
        forwards_commit,
        real_index,
    } = check;
    // A commit applies the ripple itself; every other forwarded command can only report one.
    let plans_commit: bool = trigger == Trigger::PreForward && forwards_commit;
    if trigger == Trigger::PreForward && !plans_commit {
        return clean();
    }
    let version: Rc<CandidateVersion> = match content.version(lifecycle, facts) {
        Ok(Some(found)) => found,
        Ok(None) => return clean(),
        Err(outcome) => return outcome,
    };
    let mut candidates: Vec<Candidate> =
        version.candidates().iter().map(planner_candidate).collect();
    // What: files another policy corrected in an earlier pass join the candidate list as modified.
    // Why:  a manifest the changed-package rule added was not among the originally selected paths,
    //       so without this the dependent rule would not see its raised version in the next pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of content.correctedPaths()) if (!candidates.some(c => c.path === path)) candidates.push({ path, change: 'modified' });
    // ```
    for path in content.corrected_paths() {
        let mut already_listed: bool = false;
        for known in &candidates {
            if known.path.as_slice() == path.as_slice() {
                already_listed = true;
                break;
            }
        }
        if !already_listed {
            candidates.push(Candidate {
                path,
                change: CandidateChange::Modified,
            });
        }
    }
    let request: DependentRequest<'_> = DependentRequest {
        trigger,
        forwards_commit,
        candidates: candidates.as_slice(),
    };
    if !should_plan(&request) {
        return clean();
    }
    let location: Option<RepositoryLocation> = if trigger == Trigger::DirectFix || plans_commit {
        match facts.location() {
            Ok(found) => Some(found),
            Err(message) => return failed(EngineFailureCode::ContentUnavailable, message),
        }
    } else {
        None
    };
    // The repository Git located once, never the caller's raw options: reading a relative `--git-dir` again from a
    //  discovered directory applies the caller's `-C` a second time (`repository_selection::of_identity`).
    let mut root: Option<PathBuf> = None;
    if let Some(found) = location.as_ref()
        && let Some(top) = worktree_root(&found.identity)
    {
        root = Some(top.to_path_buf());
    }
    // What: the other parents of the merge this commit concludes, parsed from `MERGE_HEAD`;
    //       `Vec::new()` makes an empty growable list (`Vec<T>`, sibling of `&[T]` and `[T; N]`).
    // Why:  a merge whose version rises all come from those parents asks nothing of their dependents,
    //       and a plain commit has no side parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mergeSides = plansCommit ? headsOfOpenMerge(gitDir).flatMap((text) => parseObjectId(text) ?? []) : [];
    // ```
    let mut merge_sides: Vec<ObjectId> = Vec::new();
    if plans_commit && let Some(git_dir) = facts.known_git_dir() {
        // What: walk every name `MERGE_HEAD` holds, one per side parent.
        // Why:  each name is one parent whose tree the planner may compare.
        for text in the_heads_of_the_open_merge(git_dir.as_path()) {
            // `.as_bytes()` borrows the text's UTF-8 bytes for the object-name parser.
            if let Some(commit) = parse_object_id(text.as_bytes()) {
                merge_sides.push(commit);
            }
        }
    }
    let listed: Vec<Vec<u8>> = candidates
        .iter()
        .filter(is_listed_change)
        .map(candidate_path)
        .collect();
    let Some((store, corrected)) = content.store_with_corrections() else {
        return failed(
            EngineFailureCode::ContentUnavailable,
            String::from(
                "mono/dependent-version-bump found no prepared candidates; this is a defect in monochromatic-git-policy-cli.",
            ),
        );
    };
    let mut workspace: LifecycleWorkspace<'_> =
        lifecycle_workspace(store, corrected, listed.as_slice(), merge_sides.as_slice());
    let findings: Vec<DependentFinding> = match find_dependent_bumps(&request, &mut workspace) {
        Ok(found) => found,
        // A commit never fails over the ripple: what the planner could not read or decide is reported, and it lands without it.
        Err(error) if plans_commit => return noted(&plan_error_message(&error)),
        Err(error) => return plan_failure(&error),
    };
    let real: RealIndexListing = added_entries(
        plans_commit,
        &findings,
        version.as_ref(),
        facts,
        location.as_ref(),
        real_index,
    );
    let mut kept: Vec<DependentFinding> = Vec::new();
    let mut proposals: Vec<Correction> = Vec::new();
    let mut notes: Vec<PolicyNote> = Vec::new();
    for finding in findings {
        // A dependent nobody can bump automatically is named by a direct command and reported by a commit, which still lands.
        let Some(bump) = finding.patch.clone() else {
            if plans_commit {
                notes.push(note_of(
                    finding.message.as_str(),
                    finding.path.as_deref(),
                    Some(crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::LEFT_ALONE_HINT),
                ));
            } else {
                kept.push(finding);
            }
            continue;
        };
        let selected: bool = version.candidate_at_path(&bump.path).is_some();
        if !plans_commit {
            if trigger == Trigger::DirectFix {
                match correction_of(&bump, selected, &mut workspace, root.as_deref()) {
                    Ok(correction) => proposals.push(correction),
                    Err(outcome) => return outcome,
                }
            }
            kept.push(finding);
            continue;
        }
        match committed_correction(&bump, selected, &mut workspace, root.as_deref(), &real) {
            Ok(correction) => {
                proposals.push(correction);
                kept.push(finding);
            }
            Err(left) => notes.push(left_behind(&bump, &left)),
        }
    }
    for correction in proposals {
        content.propose(correction);
    }
    let reported: Vec<PolicyFinding> = kept.iter().map(policy_finding).collect();
    if notes.is_empty() {
        return PolicyOutcome::Findings(reported);
    }
    return PolicyOutcome::FindingsWithNotes {
        findings: reported,
        notes,
    };
}

/// Check controls over fixture repositories stay out of the release executable.
#[cfg(test)]
#[path = "policy_dependent_version_tests.rs"]
mod tests;
