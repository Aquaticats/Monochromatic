//! What:
//!  The amend landing expectation of the concurrent scenario suite.
//! Why:
//!  A successful amend must replace its requested base or land on a branch that moved past it,
//!  changing only its selected paths and keeping its captured bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { amendLandedSafely } from './scenario-expectation-fixture.ts';
//! ```

/// Import the expectation record returned to the scenario workload.
/// What:
///     `ExpectationObservation` carries the expectation name,
///     holds flag and failure detail the report consumes.
/// Why:
///     The amend expectation reuses the invariant observation shape instead of a duplicate record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;

/// Import the existing amend verdict and its typed facts.
/// What:
///     `AmendLandingFacts` carries the observed landing and `amend_landing_verdict` decides whether it holds.
/// Why:
///     The read path must delegate every acceptance rule to the existing pure verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { amendLandingVerdict } from './scenario-outcome-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    AmendLandingFacts,
    SelectedPathBytes,
    amend_landing_verdict,
};

/// Import the observation read boundary and its repository record.
/// What:
///     `ObservationRepositoryReads` supplies Git text,
///     tree bytes,
///     ancestry and changed-path reads,
///     and `ScenarioRepository as ObservationScenarioRepository` is the record those reads address.
/// Why:
///     The amend read path stays independent of concrete Git execution and of sibling port implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads, ScenarioRepository } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    ObservationRepositoryReads,
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live scenario repository record.
/// What:
///     `ScenarioRepository as LiveScenarioRepository` is the repository setup returns to workloads.
/// Why:
///     The public entry receives the live repository and derives the observation read record from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository as LiveScenarioRepository;

/// Import the ledger attempt and captured-path records.
/// What:
///     `AttemptRecord` carries the amend outcome,
///     token,
///     selected paths and captured bytes,
///     and `CapturedPath` names one captured path with optional bytes.
/// Why:
///     The expectation reads the same shared ledger records the workload recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    CapturedPath,
};

/// Import the shared JavaScript whitespace trimmer.
/// What:
///     `trim_javascript_whitespace` removes the same leading and trailing whitespace `String.prototype.trim` removes.
/// Why:
///     Git log lines and the requested base line are trimmed with TypeScript's whitespace rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  The expectation name every amend landing verdict reports.
/// Why:
///  Workloads and reports compare this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'amend-safe'
/// ```
pub const AMEND_SAFE_NAME: &str = "amend-safe";

/// What:
///  One local-branch commit line carrying the amend token.
/// Why:
///  The landing check needs the commit object name and every parent name `git log` printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandedCommit = { oid: string; parents: string[] };
/// ```
struct LandedCommit {
    /// Commit object name from the first space-separated field.
    oid: String,
    /// Remaining space-separated fields in printed order.
    parents: Vec<String>,
}

/// What:
///  Project a ready scenario repository into the observation repository record.
/// Why:
///  Live scenario runners hold `concurrent_repository_model::ScenarioRepository`
///  and pass the converted record to `observe_run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   root, worktree, commonDir, gitDir, remote, branch, realGit, realEnv, wrapperEnv
/// }
/// ```
impl From<&LiveScenarioRepository> for ObservationScenarioRepository {
    /// What:
    ///  Copy the nine observation fields from the live repository.
    /// Why:
    ///  Observation reads only these fields and must not need the setup-only fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { root: repository.root, ... };
    /// ```
    fn from(repository: &LiveScenarioRepository) -> ObservationScenarioRepository {
        return ObservationScenarioRepository {
            root: repository.root.clone(),
            worktree: repository.worktree.clone(),
            common_dir: repository.common_dir.clone(),
            git_dir: repository.git_dir.clone(),
            remote: repository.remote.clone(),
            branch: repository.branch.clone(),
            real_git: repository.real_git.clone(),
            real_env: repository.real_env.clone(),
            wrapper_env: repository.wrapper_env.clone(),
        };
    }
}

/// What:
///  Whether one selected path's landed bytes equal the bytes the amend captured.
/// Why:
///  A captured deletion expects an absent tree path and a captured buffer expects equal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (captured.bytes === undefined) return landed === 'absent';
/// return landed !== 'absent' && landed.equals(captured.bytes);
/// ```
fn captured_bytes_match(
    captured: &CapturedPath,
    landed: Option<&[u8]>,
) -> bool {
    // What: Treat absent captured bytes as a captured deletion.
    // Why: Only an absent landed tree path matches a deletion capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (captured.bytes === undefined) return landed === 'absent';
    // ```
    let Some(captured_bytes) = captured.bytes.as_ref() else {
        return landed.is_none();
    };
    // What: Reject a captured buffer when the landed tree lacks the path.
    // Why: A missing landed path cannot equal present captured bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return landed !== 'absent' && landed.equals(captured.bytes);
    // ```
    let Some(landed_bytes) = landed else {
        return false;
    };
    // What: Compare the landed bytes with the captured bytes exactly.
    // Why: Buffer equality is byte for byte, not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return landed_bytes === captured_bytes;
    // ```
    return landed_bytes == captured_bytes.as_slice();
}

/// What:
///  Parse the trimmed `git log --format=%H %P` output into commit records.
/// Why:
///  The count check and first landing's parents come from these space-separated lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listed.split('\n').map(l => l.trim()).filter(l => l !== '').map(l => ({ oid: ..., parents: ... }))
/// ```
fn parse_landed_commits(listed: &str) -> Vec<LandedCommit> {
    // What: Collect one typed commit record per non-empty trimmed line.
    // Why: The verdict needs the exact printed commit and parent names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commits = [];
    // ```
    let mut commits: Vec<LandedCommit> = Vec::new();
    for raw_line in listed.split('\n') {
        // What: Trim this line with JavaScript whitespace rules.
        // Why: Git output ends each line with a newline and root commits leave a trailing space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = rawLine.trim();
        // ```
        let line: &str = trim_javascript_whitespace(raw_line);
        if line.is_empty() {
            continue;
        }
        // What: Split on single spaces and take the first field as the commit name.
        // Why: The remaining fields are the printed parent commit names in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [oid = '', ...parents] = line.split(' ');
        // ```
        let mut fields = line.split(' ');
        let oid: String = match fields.next() {
            Some(value) => value.to_owned(),
            None => String::new(),
        };
        let mut parents: Vec<String> = Vec::new();
        for parent in fields {
            parents.push(parent.to_owned());
        }
        commits.push(LandedCommit {
            oid,
            parents,
        });
    }
    return commits;
}

/// What:
///  Parse parent commit names from the requested base's `rev-list --parents` output.
/// Why:
///  The first line names the base itself followed by its parents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (line.split('\n')[0] ?? '').split(' ').slice(1).filter(p => p !== '')
/// ```
fn parse_requested_base_parents(output: &str) -> Vec<String> {
    // What: Trim the output and take its first line.
    // Why: `--max-count=1` prints one commit line with optional trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = output.trim().split('\n')[0] ?? '';
    // ```
    let trimmed: &str = trim_javascript_whitespace(output);
    // What: Take the first newline-separated line or empty text when none exists.
    // Why: The TypeScript fallback is an empty string for an absent first line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // trimmed.split('\n').next().unwrap_or_default()
    // ```
    let first_line: &str = trimmed.split('\n').next().unwrap_or_default();
    // What: Skip the base commit field and keep non-empty parent fields.
    // Why: Empty parent fields would confuse the verdict's parent comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line.split(' ').slice(1).filter(p => p !== '');
    // ```
    let mut parents: Vec<String> = Vec::new();
    for parent in first_line.split(' ').skip(1) {
        if !parent.is_empty() {
            parents.push(parent.to_owned());
        }
    }
    return parents;
}

/// What:
///  Build the failure expectation for a token that does not name one local-branch commit.
/// Why:
///  Zero or several matching commits are reported by count before any landing read runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'amend-safe', holds: false, detail: `amend token [${token}] names ${count} commits on local branches` }
/// ```
fn token_count_failure(
    token: &str,
    count: usize,
) -> ExpectationObservation {
    // What: Return the failed expectation with the TypeScript detail sentence.
    // Why: Workloads compare the exact detail text in reports and fixtures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'amend-safe', holds: false, detail: ... };
    // ```
    return ExpectationObservation {
        name: String::from(AMEND_SAFE_NAME),
        holds: false,
        detail: format!("amend token [{token}] names {count} commits on local branches"),
    };
}

/// What:
///  Judge a successful amend landing through the observation read boundary.
/// Why:
///  The observation record is the repository shape the read trait addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await amendLandedSafely({ repository, amend, requestedBase })
/// ```
pub async fn amend_landed_safely_with_observation_repository<
    Reads: ObservationRepositoryReads + ?Sized,
>(
    reads: &Reads,
    repository: &ObservationScenarioRepository,
    amend: &AttemptRecord,
    requested_base: &str,
) -> Result<ExpectationObservation, String> {
    // What: Accept any non-zero amend attempt without reading the repository.
    // Why: The failure is already reported by the attempt expectation and the landing is not judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (amend.outcome.exitCode !== 0) return { name: 'amend-safe', holds: true, detail: '' };
    // ```
    if amend.outcome.exit_code != 0.0 {
        return Ok(ExpectationObservation {
            name: String::from(AMEND_SAFE_NAME),
            holds: true,
            detail: String::new(),
        });
    }
    // What: Ask local branches for commits whose message carries the bracketed token.
    // Why: The landed amend is identified by that token and its printed parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = await realGit({ repository, args: ['log', '--branches', '--format=%H %P', '--fixed-strings', `--grep=[${amend.token}]`] });
    // ```
    let log_arguments: Vec<String> = vec![
        String::from("log"),
        String::from("--branches"),
        String::from("--format=%H %P"),
        String::from("--fixed-strings"),
        format!("--grep=[{}]", amend.token),
    ];
    let listed: String = reads.git_text(repository, log_arguments).await?;
    // What: Parse the commit and parent lines before checking the count.
    // Why: Zero or several matches produce the token-count detail instead of a landing verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commits = listed.split('\n')...;
    // ```
    let commits: Vec<LandedCommit> = parse_landed_commits(listed.as_str());
    if commits.len() != 1 {
        return Ok(token_count_failure(amend.token.as_str(), commits.len()));
    }
    // What: Take the single landing record or report the count when it is absent.
    // Why: The rest of the check needs that record's commit name and parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [landed] = commits;
    // if (commits.length !== 1 || landed === undefined) return { ... };
    // ```
    let Some(landed) = commits.first() else {
        return Ok(token_count_failure(amend.token.as_str(), commits.len()));
    };
    // What: Read the requested base's parent names through checked Git text.
    // Why: A replacement amend takes exactly those parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestedBaseLine = (await realGit({ repository, args: ['rev-list', '--parents', '--max-count=1', requestedBase] })).trim();
    // ```
    let rev_list_arguments: Vec<String> = vec![
        String::from("rev-list"),
        String::from("--parents"),
        String::from("--max-count=1"),
        requested_base.to_owned(),
    ];
    let requested_base_line: String = reads.git_text(repository, rev_list_arguments).await?;
    let requested_base_parents: Vec<String> =
        parse_requested_base_parents(requested_base_line.as_str());
    // What: Keep the landed commit's printed parent list for the ancestry check and verdict.
    // Why: The verdict compares all parents and the moved-branch check needs one parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observedParents = landed.parents;
    // const [observedParent] = observedParents;
    // ```
    let observed_parents: Vec<String> = landed.parents.clone();
    let observed_parent: Option<String> = observed_parents.first().cloned();
    // What: Ask whether the requested base is an ancestor of the single observed parent.
    // Why: Only a single-parent landing on a descendant of the base is a moved-branch amend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasSingleParent = observedParents.length === 1 && observedParent !== undefined;
    // const requestedBaseIsAncestorOfParent = hasSingleParent ? await isAncestor({ repository, oid: requestedBase, ref: observedParent }) : false;
    // ```
    let mut requested_base_is_ancestor_of_parent: bool = false;
    // What: Only ask ancestry when there is exactly one observed parent.
    // Why: A merge landing or root landing has no single parent to descend from the base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (observedParents.length === 1 && observedParent !== undefined) {
    //   requestedBaseIsAncestorOfParent = await isAncestor({ repository, oid: requestedBase, ref: observedParent });
    // }
    // ```
    if observed_parents.len() == 1
        && let Some(parent_name) = observed_parent.as_deref()
    {
        requested_base_is_ancestor_of_parent = reads
            .is_ancestor(repository, None, requested_base, parent_name)
            .await?;
    }
    // What: List paths the landed commit changes against its observed parent.
    // Why: A moved-branch amend is judged against that parent rather than the requested base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changedAgainstParent = observedParent === undefined ? [] : await changedPaths({ repository, commit: { oid: landed.oid, parent: observedParent, message: '' } });
    // ```
    let changed_against_parent: Vec<String> = match observed_parent.as_deref() {
        Some(parent_name) => {
            let against_parent: HistoryCommit = HistoryCommit {
                oid: landed.oid.clone(),
                parent: Some(parent_name.to_owned()),
                message: String::new(),
            };
            reads.changed_paths(repository, &against_parent).await?
        }
        None => Vec::new(),
    };
    // What: List paths the landed commit changes against the requested base.
    // Why: A replacement amend is judged against the base it replaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changedAgainstRequestedBase = await changedPaths({ repository, commit: { oid: landed.oid, parent: requestedBase, message: '' } });
    // ```
    let against_requested_base: HistoryCommit = HistoryCommit {
        oid: landed.oid.clone(),
        parent: Some(requested_base.to_owned()),
        message: String::new(),
    };
    let changed_against_requested_base: Vec<String> = reads
        .changed_paths(repository, &against_requested_base)
        .await?;
    // What: Compare every selected path's landed tree bytes with its captured bytes.
    // Why: The verdict reports each selected path whose landed bytes differ or were never captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selectedPathBytes = await Promise.all(amend.selectedPaths.map(async path => { ... }));
    // ```
    let mut selected_path_bytes: Vec<SelectedPathBytes> = Vec::new();
    for selected_path in &amend.selected_paths {
        // What: Find the captured entry for this selected path.
        // Why: A missing capture cannot certify the landed bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const captured = amend.captured.find(entry => entry.path === path);
        // ```
        let captured: Option<&CapturedPath> = amend
            .captured
            .iter()
            .find(|entry| return entry.path == *selected_path);
        let Some(captured_entry) = captured else {
            selected_path_bytes.push(SelectedPathBytes {
                path: selected_path.clone(),
                matches_captured: false,
            });
            continue;
        };
        // What: Read the landed tree bytes for this selected path.
        // Why: The comparison checks exact landed bytes or absence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const landedBytes = await treeBytes({ repository, commit: landed.oid, path });
        // ```
        let landed_bytes: Option<Vec<u8>> = reads
            .tree_bytes(repository, landed.oid.as_str(), selected_path.as_str())
            .await?;
        // What: Record whether the landed bytes equal the captured bytes.
        // Why: The verdict consumes the matchesCaptured flag per selected path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selectedPathBytes.push({ path, matchesCaptured: capturedBytesMatch({ captured, landed: landedBytes }) });
        // ```
        let matches_captured: bool = captured_bytes_match(captured_entry, landed_bytes.as_deref());
        selected_path_bytes.push(SelectedPathBytes {
            path: selected_path.clone(),
            matches_captured,
        });
    }
    // What: Assemble the typed facts for the existing pure amend verdict.
    // Why: All landing acceptance rules stay in one verdict shared with the outcome fixtures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { requestedBase, observedBase: amend.headBefore, ... };
    // ```
    let facts: AmendLandingFacts = AmendLandingFacts {
        requested_base: requested_base.to_owned(),
        observed_base: amend.head_before.clone(),
        requested_base_parents,
        observed_parents,
        selected_paths: amend.selected_paths.clone(),
        changed_against_parent,
        changed_against_requested_base,
        requested_base_is_ancestor_of_parent,
        selected_path_bytes,
    };
    // What: Decide the landing through the shared verdict.
    // Why: Details, check order and holds flag match the TypeScript oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = amendLandingVerdict(facts);
    // ```
    let verdict = amend_landing_verdict(&facts);
    // What: Return the expectation with the verdict's holds flag and detail.
    // Why: The scenario workload adds this named expectation to its returned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'amend-safe', holds: verdict.holds, detail: verdict.detail };
    // ```
    return Ok(ExpectationObservation {
        name: String::from(AMEND_SAFE_NAME),
        holds: verdict.holds,
        detail: verdict.detail,
    });
}

/// What:
///  Judge a successful amend landing for one live scenario repository.
/// Why:
///  Workloads hold the live repository record and this entry projects it for the read boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await amendLandedSafely({ repository, amend, requestedBase })
/// ```
pub async fn amend_landed_safely<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &LiveScenarioRepository,
    amend: &AttemptRecord,
    requested_base: &str,
) -> Result<ExpectationObservation, String> {
    // What: Project the live repository onto the observation read record.
    // Why: The read trait addresses the smaller record while workloads hold the live one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observationRepository = { ...repository };
    // ```
    let observation_repository: ObservationScenarioRepository =
        ObservationScenarioRepository::from(repository);
    // What: Delegate to the boundary entry with that record.
    // Why: The live entry and the observation entry share one implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await amendLandedSafely({ repository: observationRepository, amend, requestedBase });
    // ```
    return amend_landed_safely_with_observation_repository(
        reads,
        &observation_repository,
        amend,
        requested_base,
    )
    .await;
}

/// What:
///  Unit and fixture controls for the scenario amend expectation.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_expectations_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_expectations_tests.rs"]
mod tests;
