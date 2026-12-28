//! What:
//!  The optional `mono/catalog-specifiers` policy:
//!  every dependency in a tracked `package.json` is `catalog:`,
//! `catalog:<name>` or exactly `workspace:*`,
//!  and no `package.json5`,
//! `package.yaml` or `package.yml` is tracked.
//! Why:
//!  `pnpm install` accepts a literal version without a word,
//! so the repository checks the rule itself
//!      (`doc/handover/catalog-specifier-policy.md`).
//!  The rule,
//! its findings and their wording belong to the `monochromatic-catalog-specifier` crate,
//!      which the pnpm wrapper shares;
//!  this module only hands it each candidate manifest's path and its candidate bytes,
//! never the worktree's,
//!      and turns its findings into the engine's.
//!  Only the last path segment decides what a file is,
//! and it is decided on the path's raw bytes,
//!      so a manifest below a directory whose name is not UTF-8 is still checked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const c of candidates) findings.push(...(basename(c) === 'package.json' ? checkManifest(c.path, bytes(c)) : checkManifestPath(c.path) ?? []));
//! ```

/// Import the candidate's mode.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// Import the candidate change kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// Import the candidate type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::Candidate;
/// Import what one lifecycle asks for,
/// to read the snapshot the manifest is judged with.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the engine failure codes for a workspace that could not be read.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// Import the event form of a pathname.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
/// Import the lossy text of a pathname for the library's messages.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// Import the lifecycle's candidates.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// Import the finding and outcome types of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
/// Import the facts interface that prepares candidates.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The shared rule:
///  its entry for a manifest's bytes,
///  its entry for a file name alone,
///  and its finding.
use monochromatic_catalog_specifier::{
    Finding,
    WorkspaceCatalog,
    check_manifest,
    check_manifest_path,
};
/// `Rc<T>` is a shared,
///  read-only handle.
use std::rc::Rc;
/// Import the snapshot lookup shared with the workspace-catalog checks.
use super::policy_catalog_specifiers_snapshot::{
    WORKSPACE_FILE_NAME,
    file_name,
    load_workspace_bytes,
    snapshot_candidates,
};
/// The one file name whose bytes the rule reads.
pub const MANIFEST_FILE_NAME: &[u8] = b"package.json";

/// What:
///  Whether the rule looks at a candidate.
/// Why:
///   Deletions have no content and cannot add a literal version.
///  A submodule entry has no blob here and is no manifest.
///  A symbolic link is looked at:
/// its blob is the link target,
///  which the rule reports as an unreadable manifest,
/// so a link cannot hide a manifest from the policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looked = candidate.change !== 'deleted' && candidate.mode !== 'gitlink';
/// ```
fn is_looked_at(candidate: &Candidate) -> bool {
    if candidate.change == CandidateChange::Deleted {
        return false;
    }
    return candidate.mode != CandidateMode::Gitlink;
}

/// What:
///  The engine's finding for one of the rule's findings about a candidate.
///  `finding.kind.as_str()` is the rule's kebab-case kind,
///  which becomes the policy-local code.
/// Why:
///   The message is the rule's own sentence naming the file,
///  the section and the dependency with the remedy;
///  the pathname field keeps the candidate's exact bytes,
///  which the message's text cannot when the name is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const policyFinding = (f, candidate) => ({ code: f.kind, message: String(f), path: candidate.path });
/// ```
fn policy_finding(
    finding: &Finding,
    candidate: &Candidate,
) -> PolicyFinding {
    return PolicyFinding {
        code: finding.kind.as_str(),
        message: finding.to_string(),
        path: Some(EventPath::from_git_bytes(candidate.path.as_slice())),
        location: None,
        fix_available: false,
        commit_correction: None,
    };
}

/// What:
/// The rule's findings for one `package.json` candidate's snapshot bytes.
/// Why:
/// Both the normal pass and the whole-workspace pass read a manifest the same way,
/// and an unreadable candidate fails the policy instead of passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function manifestFindings(content, candidate, workspace): Promise<Finding[]> { const bytes = await content.bytes(candidate); return checkManifest(shown(candidate.path), bytes, workspace); }
/// ```
fn manifest_findings(
    content: &mut ContentState,
    candidate: &Candidate,
    workspace: Option<&WorkspaceCatalog>,
) -> Result<Vec<Finding>, PolicyOutcome> {
    let shown: String = path_message_text(candidate.path.as_slice());
    let bytes: Rc<[u8]> = content.bytes(candidate)?;
    return Ok(check_manifest(shown.as_str(), &bytes, workspace));
}

fn name_findings(candidate: &Candidate) -> Vec<Finding> {
    let shown: String = path_message_text(candidate.path.as_slice());
    return check_manifest_path(shown.as_str()).into_iter().collect();
}

fn push_findings(
    into: &mut Vec<PolicyFinding>,
    found: &[Finding],
    candidate: &Candidate,
) {
    for finding in found {
        into.push(policy_finding(finding, candidate));
    }
}

fn check_policy<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
) -> Result<Vec<PolicyFinding>, PolicyOutcome> {
    let Some(version) = content.version(lifecycle, facts)? else {
        return Ok(Vec::new());
    };
    // A `git add` stages one part of a commit that is not whole yet: the version list can be staged next,
    // or be named by the commit. The commit judges the whole, so the entry is looked up there and not here.
    // Before a push each commit was judged with its own list already.
    let judges_spelling_only: bool = matches!(
        lifecycle,
        LifecycleContent::Requested(CandidateRequest::Pushed(_) | CandidateRequest::Add(_))
    );
    let workspace_changed: bool = matches!(
        version.candidate_at_path(WORKSPACE_FILE_NAME),
        Some(candidate) if candidate.change != CandidateChange::Deleted
    );
    let mut has_manifest_candidate: bool = false;
    for candidate in version.candidates() {
        if is_looked_at(candidate) && file_name(candidate.path.as_slice()) == MANIFEST_FILE_NAME {
            has_manifest_candidate = true;
            break;
        }
    }
    let workspace: Option<WorkspaceCatalog> = if !judges_spelling_only
        && (workspace_changed || has_manifest_candidate)
    {
        match load_workspace_bytes(content, lifecycle, &version)? {
            None => None,
            Some(read) => match WorkspaceCatalog::from_yaml(read.as_ref()) {
                Ok(parsed) => Some(parsed),
                Err(reason) => {
                    return Err(PolicyOutcome::Failed {
                        code: EngineFailureCode::ContentUnavailable,
                        message: format!(
                            "monochromatic-git-policy-cli could not read pnpm-workspace.yaml: {reason}"
                        ),
                        path: None,
                    });
                }
            },
        }
    } else {
        None
    };
    let full_scan: Option<Vec<Candidate>> = if !judges_spelling_only && workspace_changed {
        Some(snapshot_candidates(content, lifecycle, None, true)?)
    } else {
        None
    };
    let mut findings: Vec<PolicyFinding> = Vec::new();
    if let Some(manifests) = full_scan {
        for candidate in version.candidates() {
            if is_looked_at(candidate) && file_name(candidate.path.as_slice()) != MANIFEST_FILE_NAME
            {
                push_findings(
                    &mut findings,
                    name_findings(candidate).as_slice(),
                    candidate,
                );
            }
        }
        for candidate in &manifests {
            let found: Vec<Finding> = manifest_findings(content, candidate, workspace.as_ref())?;
            push_findings(&mut findings, found.as_slice(), candidate);
        }
        return Ok(findings);
    }
    for candidate in version.candidates() {
        if !is_looked_at(candidate) {
            continue;
        }
        let found: Vec<Finding> = if file_name(candidate.path.as_slice()) == MANIFEST_FILE_NAME {
            manifest_findings(content, candidate, workspace.as_ref())?
        } else {
            name_findings(candidate)
        };
        push_findings(&mut findings, found.as_slice(), candidate);
    }
    return Ok(findings);
}

/// What:
///  Check every candidate of the lifecycle.
///  `<F: RepositoryFacts>` accepts any facts provider;
///  `&mut ContentState` lends the shared candidates for reading.
/// Why:
///   A `package.json` is read through the candidate bytes and checked as a whole.
///  Any other file is given to the rule by name only,
///  with no read,
/// so a `package.yaml` is refused without its bytes being fetched
///  and an ordinary file costs nothing.
///  When `pnpm-workspace.yaml` itself changes,
///  every tracked manifest of the same snapshot is judged,
/// so removing an entry still in use is refused.
///  No candidates means no findings;
///  unreadable content means the policy failed,
/// never that it passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkCatalogSpecifiers(content, lifecycle, facts): Promise<PolicyOutcome>;
/// ```
pub(crate) fn check_catalog_specifiers<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
) -> PolicyOutcome {
    return match check_policy(content, lifecycle, facts) {
        Ok(findings) => PolicyOutcome::Findings(findings),
        Err(outcome) => outcome,
    };
}

/// Check controls over real candidates stay out of the release executable.
#[cfg(test)]
#[path = "policy_catalog_specifiers_tests.rs"]
mod tests;
