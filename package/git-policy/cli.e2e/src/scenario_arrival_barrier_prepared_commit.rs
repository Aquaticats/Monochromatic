//! What:
//!  The preparation-phase barrier shared by the shared-file scenarios:
//!  a wrapper is held after it captured its changes and before the service receives its request,
//!  so two agents prepare against the same branch and the first can land before the second is released.
//! Why:
//!  The TypeScript `prepared-commit-barrier-fixture.ts` builds one marker directory per agent,
//!  starts an explicit commit with the test-only phase signal,
//!  waits for the first occurrence marker and releases it with an empty release file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { startPreparedAttempt, releasePreparedAttempt } from './prepared-commit-barrier-fixture.ts';
//! ```

/// Import the shared marker wait result and polling wait.
/// What:
///     `MarkerWait` is the `marker`,
/// `settled` or `timeout` outcome and `wait_for_marker` polls a path against a deadline.
/// Why:
///     The preparation barrier uses the same marker waiting function as every other scenario barrier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForMarker } from './process-fixture.ts';
/// ```
use crate::concurrent_process_markers::{
    MarkerWait,
    wait_for_marker,
};

/// Import the shared barrier timeout bound.
/// What:
///     `BARRIER_TIMEOUT_MILLISECONDS` is the sixty second TypeScript barrier bound.
/// Why:
///     A preparation marker wait must time out at the same bound as hook barriers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BARRIER_TIMEOUT_MS } from './barrier-fixture.ts';
/// ```
use crate::concurrent_leftovers_barrier::BARRIER_TIMEOUT_MILLISECONDS;

/// Import the explicit attempt selection mode.
/// What:
///     `AttemptMode::Explicit` selects the commit's paths after `--`.
/// Why:
///     Every prepared commit is an explicit-path attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mode: 'explicit'
/// ```
use crate::concurrent_report_ledger_model::AttemptMode;

/// Import the live scenario repository record and its path text helper.
/// What:
///     `ScenarioRepository` holds the scenario marker directory and `path_text` spells a path for the environment.
/// Why:
///     The marker directory comes from the live repository and the phase signal carries its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository.markerDir
/// ```
use crate::concurrent_repository_model::{
    ScenarioRepository,
    path_text,
};

/// Import the started attempt type and launch function.
/// What:
///     `start_attempt` captures paths and head and starts the wrapper commit,
/// returning `StartedAttempt`.
/// Why:
///     The barrier adds only the marker setup,
/// phase environment and marker wait around one commit launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    start_attempt,
};

/// Import the injectable worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts commands and answers checked queries.
/// Why:
///     Callers supply the production supervisor or a deterministic stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startAttempt({ ...context, ... })
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;

/// Import the worker repository metadata trait.
/// What:
///     `ConcurrentWorkerRepository` supplies worktree,
/// branch,
/// real Git path and environments.
/// Why:
///     Another module owns the adapter from the live scenario repository,
///     so this module accepts the trait separately while it is built first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository
/// ```
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;

/// Import the sorted environment map type.
/// What:
///     `BTreeMap<String, String>` is the owned sorted map of environment names to values (siblings `HashMap` and `Vec`).
/// Why:
///     The phase override is one complete extra environment map passed to the launch function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { [PHASE_SIGNAL_VARIABLE]: `${PREPARED_PHASE}:pause:${directory}` }
/// ```
use std::collections::BTreeMap;

/// Import the filesystem create and write calls.
/// What:
///     `std::fs` creates the marker directory and writes empty release files.
/// Why:
///     The wrapper polls the reached marker and waits for a release file's appearance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows the release directory and `PathBuf` owns the marker directory and file paths.
/// Why:
///     The returned attempt keeps its marker directory while release accepts a borrowed directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the time span type for the marker wait bound.
/// What:
///     `Duration` carries milliseconds for the marker deadline.
/// Why:
///     The shared marker wait takes a duration rather than a country-specific number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeoutMs: 60_000
/// ```
use std::time::Duration;

/// What:
///  Environment variable that pauses a wrapper at a named preparation phase.
/// Why:
///  The wrapper reads this exact variable name to reach the paused marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PHASE_SIGNAL_VARIABLE = 'CLI_GIT_TEST_ONLY_PHASE_SIGNAL';
/// ```
const PHASE_SIGNAL_VARIABLE: &str = "CLI_GIT_TEST_ONLY_PHASE_SIGNAL";

/// What:
///  Preparation phase reached after capture and before the service receives the request.
/// Why:
///  The phase word appears in the environment signal and in marker file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREPARED_PHASE = 'service-prepared';
/// ```
const PREPARED_PHASE: &str = "service-prepared";

/// What:
///  First occurrence of the preparation phase in one wrapper process.
/// Why:
///  Only the first preparation waits;
///  later replays are released in advance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREPARED_OCCURRENCE = 1;
/// ```
const PREPARED_OCCURRENCE: u32 = 1;

/// What:
///  Last preparation occurrence whose later releases are written before launch.
/// Why:
///  A wrapper may prepare again after the service sends the commit back to replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LATER_PREPARED_OCCURRENCES = 4;
/// ```
const LATER_PREPARED_OCCURRENCES: u32 = 4;

/// What:
///  How a wrapper's wait for the preparation marker ended.
/// Why:
///  Callers branch on the same three words as the shared marker wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrival = 'marker' | 'settled' | 'timeout';
/// ```
pub type PreparedArrival = MarkerWait;

/// What:
///  Wrapper held at the preparation phase with its marker directory.
/// Why:
///  Callers keep the started attempt,
///  how the wait ended and the directory holding the marker pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedAttempt = Readonly<{ attempt: StartedAttempt; arrival: PreparedArrival; directory: string }>;
/// ```
pub struct PreparedAttempt {
    /// The started commit.
    pub attempt: StartedAttempt,
    /// How the wait for the preparation marker ended.
    pub arrival: PreparedArrival,
    /// Directory holding the reached marker and release files.
    pub directory: PathBuf,
}

/// What:
///  One prepared agent and how its marker wait ended.
/// Why:
///  Expectation helpers summarize the ordered marker waits by agent label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrivalEntry = Readonly<{ label: string; arrival: PreparedArrival }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedArrivalEntry {
    /// Agent label.
    pub label: String,
    /// How the wait for the preparation marker ended.
    pub arrival: PreparedArrival,
}

/// What:
///  Build the first occurrence marker file name.
/// Why:
///  The wrapper writes this exact file at the first preparation phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${PREPARED_PHASE}-${String(PREPARED_OCCURRENCE)}.reached`
/// ```
fn marker_name() -> String {
    return format!("{PREPARED_PHASE}-{PREPARED_OCCURRENCE}.reached");
}

/// What:
///  Build one occurrence's release file name.
/// Why:
///  The wrapper waits for the release file of the occurrence it is holding at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${PREPARED_PHASE}-${String(occurrence)}.release`
/// ```
fn release_name(occurrence: u32) -> String {
    return format!("{PREPARED_PHASE}-{occurrence}.release");
}

/// What:
///  Create the marker directory and start a commit held before it is sent to the service.
/// Why:
///  Two agents prepare against the same branch and only the first waits;
///  later occurrences release at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startPreparedAttempt({ context, label, paths });
/// ```
///
/// # Errors
///  Returns the filesystem error when the directory or a later release cannot be written,
///  the launch error when the commit cannot start,
///  or the marker wait error.
pub async fn start_prepared_attempt(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    worker_repository: &dyn ConcurrentWorkerRepository,
    label: &str,
    paths: &[String],
) -> Result<PreparedAttempt, String> {
    // What: Use the shared barrier bound for the first marker wait.
    // Why:  The TypeScript fixture waits up to the same sixty seconds as every hook barrier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // timeoutMs: BARRIER_TIMEOUT_MS
    // ```
    let timeout: Duration = Duration::from_millis(BARRIER_TIMEOUT_MILLISECONDS);
    return start_prepared_attempt_with_timeout(
        process,
        repository,
        worker_repository,
        label,
        paths,
        timeout,
    )
    .await;
}

/// What:
///  Start a prepared commit with an explicit marker wait bound.
/// Why:
///  Controls exercise the timeout path without waiting sixty seconds while production keeps the fixture bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startPreparedAttempt with the wait bound passed to waitForMarker
/// ```
async fn start_prepared_attempt_with_timeout(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    worker_repository: &dyn ConcurrentWorkerRepository,
    label: &str,
    paths: &[String],
    timeout: Duration,
) -> Result<PreparedAttempt, String> {
    // What: Build the agent's own marker directory beneath the scenario marker directory.
    // Why:  The two agents must not share release files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(context.repository.markerDir, `${label}-prepared`);
    // ```
    let directory: PathBuf = repository
        .marker_dir
        .join(format!("{label}-prepared"));
    // What: Create the directory tree, including a nested label's parent folders.
    // Why:  The wrapper writes its marker into this directory and the harness writes releases there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(directory, { recursive: true });
    // ```
    fs::create_dir_all(directory.as_path()).map_err(|error| return error.to_string())?;
    // What: Write empty releases for every later preparation occurrence.
    // Why:  A commit replayed onto a moved branch prepares again and must not wait at a later occurrence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(Array.from({ length: LATER_PREPARED_OCCURRENCES - 1 }, (_, i) => writeFile(join(directory, `${PREPARED_PHASE}-${i + 2}.release`), '')));
    // ```
    for occurrence in (PREPARED_OCCURRENCE + 1)..=LATER_PREPARED_OCCURRENCES {
        let release: PathBuf = directory.join(release_name(occurrence));
        fs::write(release.as_path(), "").map_err(|error| return error.to_string())?;
    }
    // What: Build the extra environment with the pause-phase signal naming this directory.
    // Why:  The wrapper pauses at the preparation phase and writes its marker under the named directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { [PHASE_SIGNAL_VARIABLE]: `${PREPARED_PHASE}:pause:${directory}` };
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let directory_text: String = path_text(directory.as_path());
    environment.insert(
        PHASE_SIGNAL_VARIABLE.to_owned(),
        format!("{PREPARED_PHASE}:pause:{directory_text}"),
    );
    // What: Start one explicit-path commit through the supplied worker and process boundaries.
    // Why:  The base launch function owns capture, head, token, message and environment merging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await startAttempt({ ...context, label, paths, mode: 'explicit', env });
    // ```
    let attempt: StartedAttempt = start_attempt(
        process,
        worker_repository,
        label,
        paths,
        AttemptMode::Explicit,
        &environment,
        &[],
    )
    .await?;
    // What: Wait for the first occurrence marker while watching whether the commit settled.
    // Why:  A commit that fails before reaching the phase must report settled instead of waiting the full bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = await waitForMarker({ path: join(directory, PREPARED_MARKER), timeoutMs, isSettled: attempt.running.isSettled });
    // ```
    let marker_path: PathBuf = directory.join(marker_name());
    let arrival: PreparedArrival = {
        let settled = || return attempt.running().is_settled();
        let is_settled: &dyn Fn() -> bool = &settled;
        wait_for_marker(marker_path.as_path(), timeout, Some(is_settled)).await?
    };
    // What: Return the held attempt, its marker outcome and its directory.
    // Why:  The scenario releases or awaits this attempt and records its arrival expectation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { attempt, arrival, directory };
    // ```
    return Ok(PreparedAttempt {
        attempt,
        arrival,
        directory,
    });
}

/// What:
///  Release a commit held at the preparation phase.
/// Why:
///  Creating the first occurrence's empty release file lets the paused wrapper continue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await releasePreparedAttempt(directory);
/// ```
///
/// # Errors
///  Returns the filesystem error when the release file cannot be written.
pub async fn release_prepared_attempt(directory: &Path) -> Result<(), String> {
    // What: Write an empty release file for the first occurrence.
    // Why:  The wrapper polls only this file's existence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(directory, `${PREPARED_PHASE}-${PREPARED_OCCURRENCE}.release`), '');
    // ```
    let release: PathBuf = directory.join(release_name(PREPARED_OCCURRENCE));
    fs::write(release.as_path(), "").map_err(|error| return error.to_string())?;
    // What: Report success after the release file exists.
    // Why:  The caller can then await the attempt's finished record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Recording process stand-in and directory helpers for prepared commit barrier controls.
/// Why:
///  The start and release tests share one deterministic process boundary and file listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert wrapper and real-Git stand-ins recording arguments, directory and environment
/// ```
#[cfg(test)]
#[path = "scenario_arrival_barrier_prepared_commit_standin_tests.rs"]
mod standin_tests;

/// What:
///  Captured-fixture controls for prepared commit barrier starts and timeout.
/// Why:
///  The cases replay TypeScript start,
///  marker and refusal behavior against disposable inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepared_commit_barrier_cases.json start controls
/// ```
#[cfg(test)]
#[path = "scenario_arrival_barrier_prepared_commit_tests.rs"]
mod tests;

/// What:
///  Captured-fixture controls for prepared commit barrier metadata and releases.
/// Why:
///  The cases replay TypeScript release writes and rejected directory states against disposable inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepared_commit_barrier_cases.json metadata and release controls
/// ```
#[cfg(test)]
#[path = "scenario_arrival_barrier_prepared_release_tests.rs"]
mod release_tests;
