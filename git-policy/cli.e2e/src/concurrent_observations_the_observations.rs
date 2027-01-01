//! What:
//!  The leftover,
//!  staged and published checks of one scenario run observation.
//! Why:
//!  A finished repository is reduced to leftover names,
//!  staged differences and landed amends that already reached the remote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { findLeftovers, findStagedDifferences, findAmendedPublished } from './observation-fixture-the-observations.ts';
//! ```

/// Import the ordered map type for replaced path contents.
/// What:
///     `BTreeMap` keys one path to each content state landed commits replaced.
/// Why:
///     Staged checks classify each path by looking up those replaced contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, readonly ContentState[]>
/// ```
use std::collections::BTreeMap;

/// Import the ledger attempt mode and attempt record.
/// What:
///     `AttemptMode` and `AttemptRecord` identify landed amend attempts and their replaced commits.
/// Why:
///     Published amend detection filters recorded attempts by mode and exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};

/// Import the shared content comparison helper.
/// What:
///     `same_content` compares two observation content states by absence or digest.
/// Why:
///     Replaced content detection reuses the invariant checker's comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sameContent } from './invariant-fixture.ts';
/// ```
use crate::commit_invariants_checker::same_content;

/// Import the observation content and staged-difference records.
/// What:
///     `ContentState` and `StagedDifference` are the result types of these checks.
/// Why:
///     The invariant model owns both records rather than this module defining copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState, StagedDifference } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::{
    ContentState as ObservationContentState,
    StagedDifference,
};

/// Import the repository boundary records and read trait.
/// What:
///     `HistoryCommit`,
///     `ObservationRepositoryReads` and `ScenarioRepository` supply repository facts without touching Git directly.
/// Why:
///     Sibling Git and process ports implement the typed reads independently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    ObservationRepositoryReads,
    ScenarioRepository,
    observation_content_of,
};

/// What:
///  Prefix of the reference holding a commit that was built and did not land.
/// Why:
///  The kept shelf is deliberate state,
///  so the leftover check leaves its references out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_PREFIX = 'refs/cli-git/kept/';
/// ```
const KEPT_REFERENCE_PREFIX: &str = "refs/cli-git/kept/";

/// What:
///  Lists leftover transaction state for one scenario repository.
/// Why:
///  Leftover references and administrative entries after a run violate `no-leftovers`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findLeftovers(repository): Promise<readonly string[]>
/// ```
pub async fn find_leftovers<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
) -> Result<Vec<String>, String> {
    // What: Read every cli-git reference name from real Git.
    // Why: Kept references are excluded while other refs are leftovers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refs = await realGit({ repository, args: ['for-each-ref', '--format=%(refname)', 'refs/cli-git/'] });
    // ```
    let refs_text: String = reads
        .git_text(
            repository,
            vec![
                String::from("for-each-ref"),
                String::from("--format=%(refname)"),
                String::from("refs/cli-git/"),
            ],
        )
        .await?;
    // What: Keep non-empty reference lines outside the kept prefix.
    // Why: The kept shelf is deliberate state named to the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refs = refsText.split('\n').filter(line => line !== '' && !line.startsWith(KEPT_REFERENCE_PREFIX));
    // ```
    let mut found: Vec<String> = Vec::new();
    for line in refs_text.split('\n') {
        if !line.is_empty() && !line.starts_with(KEPT_REFERENCE_PREFIX) {
            found.push(String::from(line));
        }
    }
    // What: Read the recursive common-directory listing.
    // Why: Leftover transaction and capture entries are classified from these paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(repository.commonDir, { recursive: true });
    // ```
    let entries: Vec<String> = reads
        .read_common_entries(repository.common_dir.as_path())
        .await?;
    for entry in reads.classify_leftovers(entries.as_slice()) {
        found.push(format!(".git/{entry}"));
    }
    return Ok(found);
}

/// What:
///  Lists real-index paths that differ from `HEAD` and classifies each.
/// Why:
///  Observation distinguishes deliberate harness staging from index drift and landed-content reverts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findStagedDifferences({ repository, stagedByHarness, replaced }): Promise<readonly StagedDifference[]>
/// ```
pub async fn find_staged_differences<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    staged_by_harness: &[String],
    replaced: &BTreeMap<String, Vec<ObservationContentState>>,
) -> Result<Vec<StagedDifference>, String> {
    // What: List paths whose index entry differs from HEAD.
    // Why: Only those paths receive staged classification records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = (await realGit({ repository, args: ['diff','--cached','--no-renames','--name-only','-z','HEAD'] })).split('\0').filter(path => path !== '');
    // ```
    let diff_text: String = reads
        .git_text(
            repository,
            vec![
                String::from("diff"),
                String::from("--cached"),
                String::from("--no-renames"),
                String::from("--name-only"),
                String::from("-z"),
                String::from("HEAD"),
            ],
        )
        .await?;
    let mut differences: Vec<StagedDifference> = Vec::new();
    for path in diff_text.split('\0') {
        if path.is_empty() {
            continue;
        }
        // What: Read the stage-0 index entry line for this path.
        // Why: Its second field names the staged blob, absent for a staged deletion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = await realGit({ repository, args: ['ls-files','--stage','-z','--', path] });
        // ```
        let listed: String = reads
            .git_text(
                repository,
                vec![
                    String::from("ls-files"),
                    String::from("--stage"),
                    String::from("-z"),
                    String::from("--"),
                    String::from(path),
                ],
            )
            .await?;
        // What: Extract the staged blob ID when one is listed.
        // Why: A staged deletion has no blob and reduces to absent content.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const oid = listed === '' ? undefined : listed.split(' ')[1];
        // ```
        let oid: Option<&str> = if listed.is_empty() {
            None
        } else {
            listed.split(' ').nth(1)
        };
        // What: Read staged bytes through Git when a blob exists.
        // Why: Content comparison uses digests of exact bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const staged = oid === undefined ? contentOf() : contentOf(await runBytes({ command: repository.realGit, args: ['cat-file','blob', oid], cwd: repository.worktree, env: repository.realEnv }));
        // ```
        let staged: ObservationContentState = match oid {
            Some(blob_oid) => {
                let bytes: Vec<u8> = reads
                    .run_bytes(
                        repository.real_git.as_path(),
                        vec![
                            String::from("cat-file"),
                            String::from("blob"),
                            String::from(blob_oid),
                        ],
                        repository.worktree.as_path(),
                        &repository.real_env,
                    )
                    .await?;
                observation_content_of(Some(bytes.as_slice()))
            }
            None => observation_content_of(None),
        };
        // What: Check deliberate harness staging.
        // Why: Expected staging is not unexpected drift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expectedByHarness = stagedByHarness.has(path);
        // ```
        let expected_by_harness: bool = staged_by_harness.iter().any(|name| return name == path);
        // What: Check whether staged content equals content a landed commit replaced.
        // Why: Such staging would revert landed work on the next commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const revertsLandedContent = (replaced.get(path) ?? []).some(content => sameContent({ left: content, right: staged }));
        // ```
        let reverts_landed_content: bool = match replaced.get(path) {
            Some(states) => states
                .iter()
                .any(|content| return same_content(content, &staged)),
            None => false,
        };
        differences.push(StagedDifference {
            path: String::from(path),
            expected_by_harness,
            reverts_landed_content,
        });
    }
    return Ok(differences);
}

/// What:
///  Lists landed amends that replaced an already-published commit.
/// Why:
///  Commits after such an amend cannot fast-forward the remote branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findAmendedPublished({ repository, attempts, history }): Promise<readonly string[]>
/// ```
pub async fn find_amended_published<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    attempts: &[AttemptRecord],
    history: &[HistoryCommit],
) -> Result<Vec<String>, String> {
    // What: Collect landed amend commits paired with each replaced commit.
    // Why: Only exit-0 amend attempts whose token appears in history can replace published commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amends = attempts.filter(a => a.mode === 'amend' && a.outcome.exitCode === 0)
    //   .flatMap(a => history.filter(c => c.message.includes(`[${a.token}]`)).map(c => ({ oid: c.oid, replaced: a.headBefore })));
    // ```
    let mut amends: Vec<(String, String)> = Vec::new();
    for attempt in attempts {
        if attempt.mode != AttemptMode::Amend || attempt.outcome.exit_code != 0.0 {
            continue;
        }
        let token_tag: String = format!("[{}]", attempt.token);
        for commit in history {
            if commit.message.contains(token_tag.as_str()) {
                amends.push((commit.oid.clone(), attempt.head_before.clone()));
            }
        }
    }
    // What: Ask the remote whether each replaced commit is reachable from the branch.
    // Why: Only a replaced commit the remote already has makes the amend published.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const published = await Promise.all(amends.map(amend => isAncestor({ repository, gitDir: repository.remote, oid: amend.replaced, ref: `refs/heads/${repository.branch}` })));
    // ```
    let branch_reference: String = format!("refs/heads/{}", repository.branch);
    let mut landed_amends: Vec<String> = Vec::new();
    for amend in &amends {
        let published: bool = reads
            .is_ancestor(
                repository,
                Some(repository.remote.as_path()),
                amend.1.as_str(),
                branch_reference.as_str(),
            )
            .await?;
        if published {
            landed_amends.push(amend.0.clone());
        }
    }
    return Ok(landed_amends);
}

/// What:
///  Unit controls for leftover,
///  staged and published checks against the captured reference corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_observations_the_observations_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_observations_the_observations_tests.rs"]
mod tests;
