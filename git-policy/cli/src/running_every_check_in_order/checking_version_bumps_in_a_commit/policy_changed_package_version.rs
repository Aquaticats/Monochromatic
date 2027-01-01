//! What:
//!  The `mono/changed-package-version-bump` check:
//!  a registry package whose shipped content changed on `main` rises by one patch
//!  when its version is not higher than its first parent's.
//! Why:
//!  The rule lands only on `main`,
//!  so branches never pick the same next version.
//!  A hand-written higher version stays;
//!  an equal or lower one becomes a higher patch.
//!  The check plans during a wrapped `git commit` and proposes the manifest correction,
//!  which the commit adds to itself like the dependent rule does.
//!  A merge computes the same rise over the merge tree before committing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = await checkChangedPackageVersion({ content, lifecycle, facts, ... });
//! ```

/// The planner's messages for a changed-package plan.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::plan_error_message_for;
/// The planner's changed-package outcome.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_changed_packages::{
    ChangedPackagePlanOutcome,
    plan_changed_package_bumps,
};
/// The planner's mode and bump types.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::TrackedMode;
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_plan::ManifestBump;
/// The message for a version that cannot be bumped automatically.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_release::unsupported_message;
/// The candidate version type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateVersion;
/// The planner's view of the candidate state.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::dependent_version_lifecycle::{
    LifecycleWorkspace,
    lifecycle_workspace,
};
/// The finding shape and candidate helpers.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::dependent_version_policy::DependentFinding;
/// The commit path's notes,
/// real-index listing and corrections.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_commit::{
    added_entries,
    committed_correction,
    left_behind,
    note_of,
    noted,
};
/// The outcomes and finding conversion shared with the dependent policy.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_outcomes::{
    clean,
    failed,
    policy_finding,
};
/// The engine's failure codes.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The lifecycle's candidates and correction type.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
    LifecycleContent,
};
/// The finding,
/// note and outcome types.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyNote,
    PolicyOutcome,
};
/// The lifecycle point.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// The facts interface.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The repository location.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The worktree top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// The policy's stable configuration name and finding codes.
pub(crate) const CHANGED_PACKAGE_VERSION_POLICY_NAME: &str = "mono/changed-package-version-bump";
/// The finding code of a changed package whose version must rise.
pub(crate) const CHANGED_PACKAGE_VERSION_STALE_CODE: &str = "changed-package-version-stale";
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Shared immutable values.
use std::rc::Rc;

/// What:
///  Everything one changed-package check reads and returns.
/// Why:
///  The check needs the candidates,
///  the facts,
///  the trigger and whether a commit receives its corrections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedPackageCheck = { content; lifecycle; facts; trigger; forwardsCommit; realIndex };
/// ```
pub(crate) struct ChangedPackageCheck<'a, 'index, F: RepositoryFacts> {
    /// The shared candidate state.
    pub(crate) content: &'a mut ContentState,
    /// What the lifecycle asks the candidate layer for.
    pub(crate) lifecycle: &'a LifecycleContent,
    /// The repository facts this invocation reads.
    pub(crate) facts: &'a mut F,
    /// The lifecycle point.
    pub(crate) trigger: Trigger,
    /// Whether the forwarded command is `git commit`.
    pub(crate) forwards_commit: bool,
    /// The real index a landing writes.
    pub(crate) real_index: Option<&'index Path>,
}

/// What:
///  Whether a changed path lies under a workspace package directory.
/// Why:
///  A commit touching no package path cannot change any package's shipped content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const touches_package = (path) => path.split('/').length >= 4 && path.startsWith('package/');
/// ```
fn touches_package_directory(path: &[u8]) -> bool {
    if !path.starts_with(b"package/") {
        return false;
    }
    let mut slashes: usize = 0;
    for byte in path {
        if *byte == b'/' {
            slashes += 1;
        }
    }
    return slashes >= 3;
}

/// What:
///  The stale finding for one changed package bump.
/// Why:
///  The person sees the package,
///  both versions and the policy that raised it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staleFinding = (bump) => ({ code: 'changed-package-version-stale', message: `${bump.name} ships changed content on main; bump it from ${from} to ${to} in the same commit.`, path: bump.path, patch: bump });
/// ```
fn stale_finding(bump: &ManifestBump) -> DependentFinding {
    return DependentFinding {
        code: CHANGED_PACKAGE_VERSION_STALE_CODE,
        message: format!(
            "{} ships changed content on main; bump it from {} to {} in the same commit.",
            bump.planned.name, bump.planned.bump.from, bump.planned.bump.to
        ),
        path: Some(bump.path.clone()),
        patch: Some(bump.clone()),
    };
}

/// What:
///  Build the note for a package whose version cannot rise automatically on a commit.
/// Why:
///  A commit lands with the version left alone and names the package for a hand bump.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unsupportedNote = (message) => ({ message, path: undefined, hint: 'left-alone' });
/// ```
fn unsupported_note(message: String) -> PolicyNote {
    return note_of(
        message.as_str(),
        None,
        Some(crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::LEFT_ALONE_HINT),
    );
}

/// What:
///  Check the changed-package version rule on a commit landing on `main`.
/// Why:
///  Only a commit that lands on `main` receives a rise;
///  another branch plans nothing.
///  The plan's corrections are applied to the commit and installed in the worktree
///  where the copies still match `HEAD`,
///  through the same commit helpers as the dependent rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkChangedPackageVersion(check): PolicyOutcome;
/// ```
pub(crate) fn check_changed_package_version<F: RepositoryFacts>(
    check: ChangedPackageCheck<'_, '_, F>
) -> PolicyOutcome {
    let ChangedPackageCheck {
        content,
        lifecycle,
        facts,
        trigger,
        forwards_commit,
        real_index,
    } = check;
    if trigger != Trigger::PreForward || !forwards_commit {
        return clean();
    }
    let head_reference: Option<String> = match facts.head_reference() {
        Ok(found) => found,
        Err(message) => {
            return noted(
                format!("{CHANGED_PACKAGE_VERSION_POLICY_NAME} could not read the checked-out branch: {message}.")
                    .as_str(),
            );
        }
    };
    if head_reference.as_deref() != Some("refs/heads/main") {
        return clean();
    }
    let version: Rc<CandidateVersion> = match content.version(lifecycle, facts) {
        Ok(Some(found)) => found,
        Ok(None) => return clean(),
        Err(outcome) => return outcome,
    };
    let mut changed_paths: Vec<Vec<u8>> = Vec::new();
    for candidate in version.candidates().iter() {
        changed_paths.push(candidate.path.clone());
    }
    let mut touches_a_package: bool = false;
    for path in &changed_paths {
        if touches_package_directory(path.as_slice()) {
            touches_a_package = true;
            break;
        }
    }
    if !touches_a_package {
        return clean();
    }
    let location: Option<RepositoryLocation> = match facts.location() {
        Ok(found) => Some(found),
        Err(message) => return failed(EngineFailureCode::ContentUnavailable, message),
    };
    let mut root: Option<PathBuf> = None;
    if let Some(found) = location.as_ref()
        && let Some(top) = worktree_root(&found.identity)
    {
        root = Some(top.to_path_buf());
    }
    let mut listed: Vec<Vec<u8>> = Vec::new();
    for candidate in version.candidates().iter() {
        if candidate.change
            != crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange::Deleted
        {
            listed.push(candidate.path.clone());
        }
    }
    let Some((store, corrected)) = content.store_with_corrections() else {
        return failed(
            EngineFailureCode::ContentUnavailable,
            String::from(
                "mono/changed-package-version-bump found no prepared candidates; this is a defect in monochromatic-git-policy-cli.",
            ),
        );
    };
    let mut workspace: LifecycleWorkspace<'_> =
        lifecycle_workspace(store, corrected, listed.as_slice(), &[]);
    let outcome: ChangedPackagePlanOutcome =
        match plan_changed_package_bumps(&mut workspace, changed_paths.as_slice()) {
            Ok(found) => found,
            Err(error) => {
                return noted(
                    plan_error_message_for(CHANGED_PACKAGE_VERSION_POLICY_NAME, &error).as_str(),
                );
            }
        };
    let plan = match outcome {
        ChangedPackagePlanOutcome::Unsupported(unsupported) => {
            return PolicyOutcome::FindingsWithNotes {
                findings: Vec::new(),
                notes: vec![unsupported_note(unsupported_message(&unsupported))],
            };
        }
        ChangedPackagePlanOutcome::Planned(plan) => plan,
    };
    let mut findings: Vec<DependentFinding> = Vec::new();
    for bump in &plan.bumps {
        if matches!(bump.mode, TrackedMode::Regular | TrackedMode::Executable) {
            findings.push(stale_finding(bump));
        }
    }
    let real: crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_commit::RealIndexListing =
        added_entries(true, findings.as_slice(), version.as_ref(), facts, location.as_ref(), real_index);
    let mut kept: Vec<DependentFinding> = Vec::new();
    let mut proposals: Vec<Correction> = Vec::new();
    let mut notes: Vec<PolicyNote> = Vec::new();
    for finding in findings {
        let Some(bump) = finding.patch.clone() else {
            continue;
        };
        let selected: bool = version.candidate_at_path(&bump.path).is_some();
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

/// Check controls stay out of the release executable.
#[cfg(test)]
#[path = "policy_changed_package_version_tests.rs"]
mod tests;
