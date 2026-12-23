//! What:
//!  Execution helpers for the shared-file hunk pair and adjacent-edit workloads.
//! Why:
//!  The public entry point dispatches names while these helpers draw seeded values,
//!  stage prepared bytes,
//!  wait at the barrier and compose merged expectations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runSharedFilePair and sharedAdjacent.run
//! ```

/// Import the scenario context and expectation list.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger and workload source;
///     `Expectations` is the returned list.
/// Why:
///     The helpers run inside the public entry with these existing types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the ready repository and worker process boundary.
/// What:
///     `ScenarioRepository` holds paths and environments and `ConcurrentWorkerProcess` starts checks.
/// Why:
///     The shared helpers read and write files and issue real-Git tip reads through these seams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// What:
/// `ConcurrentWorkerProcess` is the injectable process boundary that starts wrapper and real-Git checks;
/// its sibling the production supervisor would spawn real programs.
/// Why:
/// the shared-file workloads start their commits and tip reads through this trait.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import real-Git checked output and worktree read/write helpers.
/// What:
///     `real_git_output` runs one checked real-Git command,
///     `read_worktree` reads base bytes and `write_worktree` stages bytes while updating the ledger.
/// Why:
///     The workload preserves the real staging and observed byte sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// import { readWorktree, writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_repository::real_git_output;
/// What:
/// `read_worktree` reads one file's bytes from the worktree without recording a write,
/// and `write_worktree` stages replacement bytes and records them in the ledger.
/// Why:
/// the workloads read the base bytes before they write each agent's edit.
use crate::concurrent_worker_worktree::{
    read_worktree,
    write_worktree,
};
/// Import the prepared commit barrier operations.
/// What:
///     `start_prepared_attempt` starts one held commit and `release_prepared_attempt` writes its release.
/// Why:
///     Both workloads prepare two agents against the base before either lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startPreparedAttempt, releasePreparedAttempt } from './prepared-commit-barrier-fixture.ts';
/// ```
use crate::scenario_arrival_barrier_prepared_commit::{
    PreparedArrivalEntry as BarrierArrivalEntry,
    PreparedAttempt,
    release_prepared_attempt,
    start_prepared_attempt,
};
/// Import the shared-file hunk content constants and builder.
/// What:
///     `FIRST_AGENT_LABEL`,
///     `SECOND_AGENT_LABEL`,
///     `SHARED_PATH`,
///     `SharedHunkContent` and `shared_hunk_content` prepare both hunk texts.
/// Why:
///     The workload writes these exact prepared bytes before each launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_PATH, sharedHunkContent } from './shared-file-hunk-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    FIRST_AGENT_LABEL as HUNK_FIRST_AGENT_LABEL,
    SECOND_AGENT_LABEL as HUNK_SECOND_AGENT_LABEL,
    SHARED_PATH,
    SharedHunkContent,
    shared_hunk_content,
};
/// Import the shared-file hunk expectation helpers and run record.
/// What:
///     `SharedHunkRun` holds the attempts and arrivals and the expectation functions judge the tip and exits.
/// Why:
///     The workload delegates all named checks to the merged helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedNonOverlappingExpectations, sharedOverlapExpectations } from './shared-file-hunk-expectations-fixture.ts';
/// ```
use crate::scenario_file_hunks_expectations::{
    SharedHunkRun,
    shared_non_overlapping_expectations,
    shared_overlap_expectations,
};
/// Import the adjacent-edit content constants and builder.
/// What:
///     `AdjacentPlacement`,
///     labels and `adjacent_edit_content` prepare the two adjacent texts.
/// Why:
///     The adjacent workload writes these exact bytes before each launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentEditContent } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentPlacement,
    FIRST_AGENT_LABEL as ADJACENT_FIRST_AGENT_LABEL,
    SECOND_AGENT_LABEL as ADJACENT_SECOND_AGENT_LABEL,
    adjacent_edit_content,
};
/// Import the adjacent expectation helper and run record.
/// What:
///     `AdjacentRun` holds both attempts and the seeded line and placement and `adjacent_expectations` judges the tip.
/// Why:
///     The workload delegates every named adjacent check to the merged helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentExpectations } from './subsumption-adjacent-edits-expectations-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_expectations::{
    AdjacentRun,
    PreparedArrivalEntry as AdjacentArrivalEntry,
    adjacent_expectations,
};
/// Import the service settlement wait.
/// What:
///     `settle_service_work` waits for after-commit work records to leave outstanding states.
/// Why:
///     The shared-file pair settles the first landing before restarting the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './service-settle-fixture.ts';
/// ```
use crate::scenario_claim_settlement::settle_service_work;
/// Import the canonical line splitter and seeded random types.
/// What:
///     `split_lines` decodes the base bytes and `SeededRandom` supplies seeded draws and rejection text.
/// Why:
///     The helpers read base lines and convert seeded refusals to the public string error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { splitLines } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::split_lines;
/// What:
/// `SeededRandom` supplies the seeded draws
/// and `SeededRandomError` is the rejection type an out-of-range integer draw answers.
/// Why:
/// the workloads draw their line and offset decisions and word their refusals through this pair.
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import the service restart boundary and arrival adapters from the parent.
/// What:
///     `SharedEditsService` restarts the service and the adapters implement the merged expectation traits.
/// Why:
///     The shared-file pair uses both through their typed integration points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service.restart();
/// ```
use super::SharedEditsService;
/// What:
/// `AdjacentArrivalChecks` is the adjacent-edit expectation adapter
/// and `SharedHunkArrivalChecks` is the hunk expectation adapter.
/// Why:
/// the adjacent-edit workload and the hunk workload each pass their own adapter into the shared checks.
use super::workload_shared_edits_arrival_checks::{
    AdjacentArrivalChecks,
    SharedHunkArrivalChecks,
};

///  Draw one inclusive integer from the scenario's seeded workload source.
/// Why:
///  The hunk starts use unsigned line indices while the seeded generator returns a JavaScript-safe signed integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.random.integer(range)
/// ```
pub(super) fn draw_line_index(
    random: &mut SeededRandom,
    min: i64,
    max: i64,
) -> Result<usize, String> {
    // What: Draw one inclusive integer and convert its seeded rejection into a string.
    // Why: All three hunk start ranges are non-negative and fit `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = random.integer({ min, max });
    // ```
    let value_result: Result<i64, SeededRandomError> = random.integer_i64(min, max);
    // What: Match the seeded result to either convert the chosen line or return its message.
    // Why: The public workload error channel carries the captured message text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // the throw becomes Err(message)
    // ```
    let value: i64 = match value_result {
        Ok(chosen) => chosen,
        Err(error) => return Err(error.message().to_owned()),
    };
    // What: Return the non-negative line index as `usize`.
    // Why: The hunk content builder indexes the line slice with `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Ok(value as usize);
}

/// What:
///  Read the shared file's base lines,
///  using the TypeScript fallback text when the worktree path is absent.
/// Why:
///  Both scenarios split the base bytes into lines before preparing either agent's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = (await readWorktree({ repository, path: SHARED_PATH })).bytes ?? Buffer.from('\n');
/// ```
async fn read_shared_base_lines(
    repository: &ScenarioRepository,
) -> Result<Vec<String>, String> {
    // What: Read the shared path from the worktree and record its content.
    // Why: The launch capture of each agent reads the worktree directly later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = await readWorktree({ repository, path: SHARED_PATH });
    // ```
    let captured = read_worktree(repository, SHARED_PATH).await?;
    // What: Pull the bytes out or use the one-newline fallback.
    // Why: The TypeScript fallback is `Buffer.from('\n')`, which decodes to one empty line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = captured.bytes ?? Buffer.from('\n');
    // ```
    let bytes: &[u8] = match captured.bytes.as_ref() {
        Some(content) => content.as_slice(),
        None => b"\n",
    };
    // What: Split the base bytes with the shared canonical line splitter.
    // Why: Both content builders expect lines without terminators.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return splitLines(base);
    // ```
    return Ok(split_lines(bytes));
}

/// What:
///  Read the branch tip's shared file text through real Git.
/// Why:
///  Both scenarios check the branch tip bytes after both attempts finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await realGit({ repository: context.repository, args: ['cat-file', 'blob', `HEAD:${SHARED_PATH}`] });
/// ```
async fn read_tip_text(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
) -> Result<String, String> {
    // What: Run `git cat-file blob HEAD:shared.txt` with the real-Git environment.
    // Why: The checked output is the exact text the tip check compares with intended bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await realGit({ repository, args: ['cat-file', 'blob', `HEAD:${SHARED_PATH}`] });
    // ```
    let tip_argument: String = format!("HEAD:{SHARED_PATH}");
    return real_git_output(
        process,
        repository,
        &["cat-file", "blob", tip_argument.as_str()],
    )
    .await;
}

/// What:
///  Start one prepared commit for the shared file.
/// Why:
///  Both scenarios hold two single-path explicit commits at the service-prepared phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startPreparedAttempt({ context, label, paths: [SHARED_PATH] });
/// ```
async fn start_shared_prepared_attempt(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    label: &str,
) -> Result<PreparedAttempt, String> {
    // What: Pass the one shared path as the explicit path list.
    // Why: The attempt record and expectation check both name this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [SHARED_PATH];
    // ```
    let paths: [String; 1] = [SHARED_PATH.to_owned()];
    // What: Start the prepared attempt through the real barrier helper.
    // Why: Marker directories,
    //       later release files,
    //       phase environment and the marker wait stay in one module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await startPreparedAttempt({ context, label, paths });
    // ```
    return start_prepared_attempt(process, repository, repository, label, &paths).await;
}

/// What:
///  Execute either shared-file hunk scenario with the drawn hunk starts.
/// Why:
///  The two scenarios differ only in their second hunk start and final expectation helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runSharedFilePair({ context, firstFrom, secondFrom })
/// ```
pub(super) async fn run_shared_pair(
    context: &mut ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &dyn SharedEditsService,
    first_from: usize,
    second_from: usize,
    overlapping: bool,
) -> Result<Expectations, String> {
    // What: Read the base shared file lines before either agent edits.
    // Why: Both prepared texts start from this same base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = (await readWorktree(...)).bytes ?? Buffer.from('\n');
    // ```
    let base_lines: Vec<String> = read_shared_base_lines(context.repository).await?;
    // What: Build the first agent's text,
    //       the independent second agent's text and their combined merge text.
    // Why: The expectations check each capture and the merged or first-only tip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = sharedHunkContent({ baseLines: splitLines(base), firstFrom, secondFrom });
    // ```
    let content: SharedHunkContent = shared_hunk_content(&base_lines, first_from, second_from);
    // What: Write the first agent's intended bytes into the shared path.
    // Why: The first launch captures the worktree bytes at invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: SHARED_PATH, bytes: Buffer.from(content.first) });
    // ```
    let _first_write: () = write_worktree(
        context.repository,
        context.ledger,
        SHARED_PATH,
        Some(content.first.as_bytes()),
    )
    .await?;
    // What: Start the first prepared attempt under the first agent label.
    // Why: It stays held at the preparation marker until released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = await startPreparedAttempt({ context, label: FIRST_AGENT_LABEL, paths: [SHARED_PATH] });
    // ```
    let first = start_shared_prepared_attempt(
        process,
        context.repository,
        HUNK_FIRST_AGENT_LABEL,
    )
    .await?;
    // What: Write the second agent's independently prepared bytes.
    // Why: The second launch must capture its own base-relative edit, not the first edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: SHARED_PATH, bytes: Buffer.from(content.second) });
    // ```
    let _second_write: () = write_worktree(
        context.repository,
        context.ledger,
        SHARED_PATH,
        Some(content.second.as_bytes()),
    )
    .await?;
    // What: Start the second prepared attempt behind the first.
    // Why: Both agents now prepared before either was released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = await startPreparedAttempt({ context, label: SECOND_AGENT_LABEL, paths: [SHARED_PATH] });
    // ```
    let second = start_shared_prepared_attempt(
        process,
        context.repository,
        HUNK_SECOND_AGENT_LABEL,
    )
    .await?;
    // What: Release the first agent and await its finished record.
    // Why: The first landing establishes the branch the second replays onto.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releasePreparedAttempt(first.directory);
    // const firstRecord = await first.attempt.finished;
    // ```
    release_prepared_attempt(first.directory.as_path()).await?;
    let first_record = first.attempt.finish(context.ledger).await?;
    // What: Wait for the first landing's after-commit work records to settle.
    // Why: The service records must finish before the service is restarted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await settleServiceWork(gitDir);
    // ```
    let _unsettled: Vec<String> = settle_service_work(context.repository.git_dir.as_path())
        .await
        .map_err(|error| return error.to_string())?;
    // What: Restart the scenario service with no fault.
    // Why: A fresh service remembers no landed capture stamp,
    //       so the second attempt replays by subsumption and merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await service.restart();
    // ```
    service.restart().await?;
    // What: Release the second agent and await its finished record.
    // Why: Its replay decides whether the two hunks merge or conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releasePreparedAttempt(second.directory);
    // const secondRecord = await second.attempt.finished;
    // ```
    release_prepared_attempt(second.directory.as_path()).await?;
    let second_record = second.attempt.finish(context.ledger).await?;
    // What: Read the shared path text at the branch tip with real Git.
    // Why: The expected tip distinguishes a clean merge,
    //       a first-only conflict landing and a lost edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tip = await realGit({ repository: context.repository, args: ['cat-file', 'blob', `HEAD:${SHARED_PATH}`] });
    // ```
    let tip: String = read_tip_text(process, context.repository).await?;
    // What: Record both marker wait results under their agent labels in agent order.
    // Why: The preparation expectation checks every entry arrived at its marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrivals = [{ label: FIRST_AGENT_LABEL, arrival: first.arrival }, { label: SECOND_AGENT_LABEL, arrival: second.arrival }];
    // ```
    let arrivals: Vec<BarrierArrivalEntry> = vec![
        BarrierArrivalEntry {
            label: HUNK_FIRST_AGENT_LABEL.to_owned(),
            arrival: first.arrival,
        },
        BarrierArrivalEntry {
            label: HUNK_SECOND_AGENT_LABEL.to_owned(),
            arrival: second.arrival,
        },
    ];
    // What: Assemble the shared-file run record the merged expectation helpers read.
    // Why: Its attempt order,
    //       arrivals,
    //       tip and content are every input to those checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = { attempts: [firstRecord, secondRecord], arrivals, tip, content };
    // ```
    let run: SharedHunkRun<BarrierArrivalEntry> = SharedHunkRun {
        attempts: [first_record, second_record],
        arrivals,
        tip,
        content,
    };
    // What: Choose the merged expectation helper for the overlap behavior.
    // Why: Far-apart hunks must both land while overlapping hunks must leave one conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return overlapping ? sharedOverlapExpectations(run) : sharedNonOverlappingExpectations(run);
    // ```
    let checks = SharedHunkArrivalChecks;
    if overlapping {
        return Ok(shared_overlap_expectations(&checks, &run));
    }
    // What: Return the far-apart hunk expectations.
    // Why: This is the non-overlapping scenario's acceptance record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sharedNonOverlappingExpectations(run);
    // ```
    return Ok(shared_non_overlapping_expectations(&checks, &run));
}

/// What:
///  Convert the prepared barrier marker outcome into the adjacent expectation's marker outcome.
/// Why:
///  The two merged sibling modules define separate enums with the same marker,
///  settled and timeout meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// arrival // 'marker' | 'settled' | 'timeout'
/// ```
fn adjacent_marker_wait(
    wait: crate::concurrent_process_markers::MarkerWait,
) -> crate::concurrent_leftovers_barrier::MarkerWait {
    // What: Map each prepared barrier outcome to the adjacent module variant.
    // Why: The adjacent run record expects the adjacent module's arrival type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return wait;
    // ```
    return match wait {
        crate::concurrent_process_markers::MarkerWait::Marker => {
            crate::concurrent_leftovers_barrier::MarkerWait::Marker
        }
        crate::concurrent_process_markers::MarkerWait::Settled => {
            crate::concurrent_leftovers_barrier::MarkerWait::Settled
        }
        crate::concurrent_process_markers::MarkerWait::Timeout => {
            crate::concurrent_leftovers_barrier::MarkerWait::Timeout
        }
    };
}

/// What:
///  Execute the adjacent-edit subsumption scenario with its seeded line and placement.
/// Why:
///  The second agent edits beside the first and captures both edits,
///  so both land and the tip must hold the second agent's captured bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedAdjacent.run(context)
/// ```
pub(super) async fn run_adjacent(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    at: i64,
    placement: AdjacentPlacement,
) -> Result<Expectations, String> {
    // What: Read the shared file's base lines.
    // Why: Both adjacent prepared texts start from this base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = (await readWorktree(...)).bytes ?? Buffer.from('\n');
    // ```
    let base_lines: Vec<String> = read_shared_base_lines(context.repository).await?;
    // What: Build the first agent's edit and the second agent's adjacent edit text.
    // Why: The expectations compare captures and the tip against these two exact strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = adjacentEditContent({ baseLines: splitLines(base), at, placement });
    // ```
    let content = match adjacent_edit_content(&base_lines, at, placement) {
        Ok(value) => value,
        Err(error) => return Err(error.message().to_owned()),
    };
    // What: Write the first agent's lines into the shared path.
    // Why: The first launch captures these exact bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: SHARED_PATH, bytes: Buffer.from(content.first) });
    // ```
    let _first_write: () = write_worktree(
        context.repository,
        context.ledger,
        SHARED_PATH,
        Some(content.first.as_bytes()),
    )
    .await?;
    // What: Start the first prepared commit and hold it at the preparation marker.
    // Why: The second agent prepares while the first is still unlanded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = await startPreparedAttempt({ context, label: FIRST_AGENT_LABEL, paths: [SHARED_PATH] });
    // ```
    let first = start_shared_prepared_attempt(
        process,
        context.repository,
        ADJACENT_FIRST_AGENT_LABEL,
    )
    .await?;
    // What: Write the second agent's lines holding both edits.
    // Why: Its captured bytes are the branch tip expected after both land.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: SHARED_PATH, bytes: Buffer.from(content.second) });
    // ```
    let _second_write: () = write_worktree(
        context.repository,
        context.ledger,
        SHARED_PATH,
        Some(content.second.as_bytes()),
    )
    .await?;
    // What: Start the second prepared commit behind the first.
    // Why: Both agents prepared against the base before either lands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = await startPreparedAttempt({ context, label: SECOND_AGENT_LABEL, paths: [SHARED_PATH] });
    // ```
    let second = start_shared_prepared_attempt(
        process,
        context.repository,
        ADJACENT_SECOND_AGENT_LABEL,
    )
    .await?;
    // What: Release the first agent and await its finished record.
    // Why: The first edit lands before the second replays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releasePreparedAttempt(first.directory);
    // const firstRecord = await first.attempt.finished;
    // ```
    release_prepared_attempt(first.directory.as_path()).await?;
    let first_record = first.attempt.finish(context.ledger).await?;
    // What: Release the second agent and await its finished record.
    // Why: Its captured bytes already hold both edits and replay onto the first landing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releasePreparedAttempt(second.directory);
    // const secondRecord = await second.attempt.finished;
    // ```
    release_prepared_attempt(second.directory.as_path()).await?;
    let second_record = second.attempt.finish(context.ledger).await?;
    // What: Read the shared path text at the branch tip with real Git.
    // Why: The final expectation checks the tip holds the second agent's captured bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tip = await realGit({ repository: context.repository, args: ['cat-file', 'blob', `HEAD:${SHARED_PATH}`] });
    // ```
    let tip: String = read_tip_text(process, context.repository).await?;
    // What: Record the two marker arrivals under the adjacent module's entry type.
    // Why: The adjacent expectation trait takes its own arrival record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrivals = [{ label: FIRST_AGENT_LABEL, arrival: first.arrival }, { label: SECOND_AGENT_LABEL, arrival: second.arrival }];
    // ```
    let arrivals: Vec<AdjacentArrivalEntry> = vec![
        AdjacentArrivalEntry {
            label: ADJACENT_FIRST_AGENT_LABEL.to_owned(),
            arrival: adjacent_marker_wait(first.arrival),
        },
        AdjacentArrivalEntry {
            label: ADJACENT_SECOND_AGENT_LABEL.to_owned(),
            arrival: adjacent_marker_wait(second.arrival),
        },
    ];
    // What: Assemble the adjacent run record including the seeded line and placement.
    // Why: The tip failure detail prints both seeded decisions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = { attempts: [firstRecord, secondRecord], arrivals, tip, content, at, placement };
    // ```
    let run: AdjacentRun = AdjacentRun {
        attempts: [first_record, second_record],
        arrivals,
        tip,
        content,
        at,
        placement,
    };
    // What: Build the adjacent expectations through the shared barrier adapter.
    // Why: The merged helper owns every expectation name and detail string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return adjacentExpectations(run);
    // ```
    let checks = AdjacentArrivalChecks;
    return Ok(adjacent_expectations(&run, &checks));
}
