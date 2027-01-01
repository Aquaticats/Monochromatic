//! What:
//!  The attempt contents,
//!  hook checks,
//!  acceptable-content closure and settled push records of an attempt observation.
//! Why:
//!  Attempt collection measures landed bytes against captured bytes,
//!  clean merges and later captures,
//!  and counts settled records through the shared work-record reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { acceptableContents, laterCaptureContents, settledPushRecords, EDITOR_TRAILER } from './observation-attempt-fixture-the-attempt-parts.ts';
//! ```

/// Import ordered maps and byte buffers for lookup and merge inputs.
/// What:
///     `BTreeMap` holds settled record counts and `Vec<u8>` carries exact content bytes.
/// Why:
///     Public result types reuse the ledger and observation models.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Map<string, number>; Buffer
/// ```
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    path::Path,
};

/// Import the serialization traits for hook checks stored in fixture inputs.
/// What:
///     `Deserialize` reads hook-check booleans from JSON and `Serialize` writes them back.
/// Why:
///     Captured observation cases store this input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the shared invariant content comparison.
/// What:
///     `same_content` compares two observation content states by absence or digest.
/// Why:
///     Later capture checks compare captured bytes with the landed parent's content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sameContent } from './invariant-fixture.ts';
/// ```
use crate::commit_invariants_checker::same_content;

/// Import the observation content state.
/// What:
///     `ContentState` is the invariant model's content state returned in acceptable lists.
/// Why:
///     The checker consumes this existing type rather than a duplicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ContentState as ObservationContentState;

/// Import the ledger attempt and captured path records.
/// What:
///     `CapturedBytes`,
///     `CapturedPath`,
///     `AttemptMode` and `AttemptRecord` are the existing attempt inputs.
/// Why:
///     Attempt logic reads these shared ledger types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, CapturedPath } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    CapturedBytes,
    CapturedPath,
};

/// Import the repository boundary records and read trait.
/// What:
///     `HistoryCommit`,
///     `MergeOutcome`,
///     `ObservationRepositoryReads` and `ScenarioRepository` supply repository facts.
/// Why:
///     Tree reads,
///     chains and three-way merges arrive through the typed read seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ObservationRepositoryReads,
    ScenarioRepository,
    observation_content_of,
};

/// Import the shared work-record readers and record-name digest helper.
/// What:
///     `WorkRecordRepository`,
///     `push_branch_suffix` and `push_record_names` list current branch push records.
/// Why:
///     The work-record port already reads those directories and computes branch suffixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushBranchSuffix, pushRecordNames } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::{
    WorkRecordRepository,
    push_branch_suffix,
    push_record_names,
};

/// What:
///  Facts the scenario's setup makes checkable.
/// Why:
///  Missing facts mean the scenario did not install that hook,
///  while false and zero are real observations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookChecks = Readonly<{ editorTrailer: boolean; afterCommitRecords: boolean; signature: boolean }>;
/// ```
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HookChecks {
    /// The scenario's message editor appends a trailer.
    pub editor_trailer: bool,
    /// The service settles one push record per landed commit.
    pub after_commit_records: bool,
    /// Commits are SSH-signed.
    pub signature: bool,
}

/// What:
///  Trailer the scripted message editor appends.
/// Why:
///  Landing observations check whether the landed message carries this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EDITOR_TRAILER = 'E2E-Editor-Checked: yes';
/// ```
pub const EDITOR_TRAILER: &str = "E2E-Editor-Checked: yes";

/// What:
///  Name prefix of one push record in the service's work directory.
/// Why:
///  Record names strip this prefix before extracting the commit object name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_RECORD_PREFIX = 'push-';
/// ```
const PUSH_RECORD_PREFIX: &str = "push-";

/// What:
///  Work states whose records the service has finished with.
/// Why:
///  Settled push counts include both terminal states and exclude active work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_STATES = ['done', 'failed'];
/// ```
const SETTLED_STATES: [&str; 2] = ["done", "failed"];

/// What:
///  Lists every content the invariant accepts for one captured path.
/// Why:
///  A commit may land captured bytes directly or a clean merge onto the landed parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// acceptableContents({ repository, captured, parent, headBefore, onlyBase }): Promise<readonly ContentState[]>
/// ```
pub async fn acceptable_contents<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    captured: &CapturedPath,
    parent: Option<&str>,
    head_before: &str,
    only_base: Option<&str>,
) -> Result<Vec<ObservationContentState>, String> {
    // What: Reduce the captured bytes to the always-acceptable direct content.
    // Why: Direct captured bytes are acceptable even when no parent or bytes exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = contentOf(captured.bytes);
    // ```
    let direct: ObservationContentState =
        observation_content_of(captured.bytes.as_ref().map(CapturedBytes::as_slice));
    // What: Stop early when there is no distinct landed parent or no capture bytes.
    // Why: Only a parent other than HEAD before invocation can contribute merge results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent === undefined || captured.bytes === undefined || parent === headBefore) return [direct];
    // ```
    let Some(parent_oid) = parent else {
        return Ok(vec![direct]);
    };
    let Some(other_bytes) = captured.bytes.as_ref().map(CapturedBytes::as_slice) else {
        return Ok(vec![direct]);
    };
    if parent_oid == head_before {
        return Ok(vec![direct]);
    }
    // What: Read the landed parent's bytes for this path.
    // Why: An absent parent path has no merge closure to measure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = await treeBytes({ repository, commit: parent, path: captured.path });
    // ```
    let current: Option<Vec<u8>> = reads
        .tree_bytes(repository, parent_oid, captured.path.as_str())
        .await?;
    let Some(current_bytes) = current else {
        return Ok(vec![direct]);
    };
    // What: Choose candidate preparation bases,
    //  the caller's single base or the first-parent chain excluding the parent itself.
    // Why: A moved amend merges from only the commit it asked to replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bases = onlyBase === undefined
    //   ? (await firstParentChain({ repository, newest: parent, oldest: headBefore })).filter(oid => oid !== parent)
    //   : [onlyBase];
    // ```
    let bases: Vec<String> = match only_base {
        Some(base) => vec![String::from(base)],
        None => {
            let chain: Vec<String> = reads
                .first_parent_chain(repository, parent_oid, head_before)
                .await?;
            let mut selected: Vec<String> = Vec::new();
            for oid in chain {
                if oid != parent_oid {
                    selected.push(oid);
                }
            }
            selected
        }
    };
    // What: Start the acceptable list with direct captured content.
    // Why: Clean merges append after it in base order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [direct, ...cleanMerges];
    // ```
    let mut acceptable: Vec<ObservationContentState> = vec![direct];
    for base in bases {
        // What: Read the candidate base's bytes for this path.
        // Why: An absent base is a conflict and contributes no merge result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baseBytes = await treeBytes({ repository, commit: base, path: captured.path });
        // ```
        let base_bytes: Option<Vec<u8>> = reads
            .tree_bytes(repository, base.as_str(), captured.path.as_str())
            .await?;
        let Some(base_value) = base_bytes else {
            continue;
        };
        // What: Three-way merge the captured bytes onto the parent from this base.
        // Why: Only clean merged bytes are acceptable content states.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const merged = await mergeOnto({ repository, current, base: baseBytes, other });
        // ```
        let merged: MergeOutcome = reads
            .merge_onto(
                repository,
                current_bytes.as_slice(),
                base_value.as_slice(),
                other_bytes,
            )
            .await?;
        if let MergeOutcome::Merged {
            bytes,
        } = merged
        {
            acceptable.push(observation_content_of(Some(bytes.as_slice())));
        }
    }
    return Ok(acceptable);
}

/// What:
///  Lists the landed parent's content when a later explicit capture of that path landed it.
/// Why:
///  Concurrent commits preserve the later capture as sequential commits would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// laterCaptureContents({ repository, attempt, captured, parent, attempts, history }): Promise<readonly ContentState[]>
/// ```
pub async fn later_capture_contents<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    attempt: &AttemptRecord,
    captured: &CapturedPath,
    parent: Option<&str>,
    attempts: &[AttemptRecord],
    history: &[HistoryCommit],
) -> Result<Vec<ObservationContentState>, String> {
    // What: Return no extra content unless this explicit attempt landed on a moved parent.
    // Why: Amend and index modes and an unchanged parent need no later-capture allowance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent === undefined || parent === attempt.headBefore || attempt.mode !== 'explicit') return [];
    // ```
    let Some(parent_oid) = parent else {
        return Ok(Vec::new());
    };
    if parent_oid == attempt.head_before || attempt.mode != AttemptMode::Explicit {
        return Ok(Vec::new());
    }
    // What: Read the landed parent's content for this path.
    // Why: A later capture is acceptable only when it matches this content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = stateOf(await treeBytes({ repository, commit: parent, path: captured.path }));
    // ```
    let current_bytes: Option<Vec<u8>> = reads
        .tree_bytes(repository, parent_oid, captured.path.as_str())
        .await?;
    let current: ObservationContentState = observation_content_of(current_bytes.as_deref());
    // What: Collect the commits the replay moved over between HEAD before invocation and the parent.
    // Why: Only commits inside this first-parent span can show a later capture landed in between.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = new Set((await firstParentChain({ repository, newest: parent, oldest: attempt.headBefore })).filter(oid => oid !== attempt.headBefore));
    // ```
    let chain: Vec<String> = reads
        .first_parent_chain(repository, parent_oid, attempt.head_before.as_str())
        .await?;
    let mut moved: BTreeSet<String> = BTreeSet::new();
    for oid in chain {
        if oid != attempt.head_before {
            moved.insert(oid);
        }
    }
    // What: Search every later explicit attempt for one capturing the same bytes.
    // Why: A later capture whose token lies on a moved commit explains the parent's content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landedLater = attempts.some(other => other.startedAt > attempt.startedAt && other.mode === 'explicit'
    //   && other.captured.some(entry => entry.path === captured.path && sameContent({ left: contentOf(entry.bytes), right: current }))
    //   && history.some(commit => moved.has(commit.oid) && commit.message.includes(`[${other.token}]`)));
    // ```
    let mut landed_later: bool = false;
    for other in attempts {
        if !(other.started_at > attempt.started_at && other.mode == AttemptMode::Explicit) {
            continue;
        }
        let mut same_content_capture: bool = false;
        for entry in &other.captured {
            if entry.path != captured.path {
                continue;
            }
            let entry_state: ObservationContentState =
                observation_content_of(entry.bytes.as_ref().map(CapturedBytes::as_slice));
            if same_content(&entry_state, &current) {
                same_content_capture = true;
                break;
            }
        }
        if !same_content_capture {
            continue;
        }
        let token_tag: String = format!("[{}]", other.token);
        for commit in history {
            if moved.contains(commit.oid.as_str()) && commit.message.contains(token_tag.as_str()) {
                landed_later = true;
                break;
            }
        }
        if landed_later {
            break;
        }
    }
    if landed_later {
        return Ok(vec![current]);
    }
    return Ok(Vec::new());
}

/// What:
///  Counts settled push work records per landed commit for one branch.
/// Why:
///  The service moves each push record to `done` or `failed` after a landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settledPushRecords(repository: { branch, gitDir }): Promise<ReadonlyMap<string, number>>
/// ```
pub fn settled_push_records(
    git_dir: &Path,
    branch: &str,
) -> Result<BTreeMap<String, u32>, String> {
    // What: List terminal push records through the shared work-record reader.
    // Why: Branch-suffixed names and missing directories follow that port's rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = await pushRecordNames({ repository, states: ['done', 'failed'] });
    // ```
    let work_repository: WorkRecordRepository = WorkRecordRepository {
        git_dir,
        common_dir: git_dir,
        branch,
    };
    let names: Vec<String> = push_record_names(&work_repository, Some(SETTLED_STATES.as_slice()))
        .map_err(|error| return error.to_string())?;
    // What: Compute the branch suffix once for extracting commit object names.
    // Why: Record names are `push-<oid><suffix>` for the current branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix = pushBranchSuffix(repository.branch);
    // ```
    let suffix: String = push_branch_suffix(branch);
    // What: Count one occurrence per terminal state record.
    // Why: A commit present in both done and failed counts twice as the TypeScript map does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts = new Map<string, number>();
    // ```
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    let prefix_length: usize = PUSH_RECORD_PREFIX.len();
    for name in names {
        if name.len() < prefix_length + suffix.len() {
            continue;
        }
        let end: usize = name.len() - suffix.len();
        let oid: &str = &name[prefix_length..end];
        let count: &mut u32 = counts.entry(String::from(oid)).or_insert(0);
        *count += 1;
    }
    return Ok(counts);
}

/// What:
///  Unit controls for acceptable contents,
///  later captures and settled push records.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_observations_attempt_parts_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_observations_attempt_parts_tests.rs"]
mod tests;
