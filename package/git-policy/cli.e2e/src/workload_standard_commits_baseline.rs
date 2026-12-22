//! What:
//!  The explicit-path and index baseline commit workloads.
//! Why:
//!  `baseline-explicit-commit` proves modify,
//!  add and delete through sequential explicit-path commits,
//!  and `baseline-index-commit` proves one index commit beside an unrelated unstaged edit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // explicitCommit and indexCommit from './scenario-baseline-commit-fixture.ts'
//! ```

/// Import the expectation record type.
/// What:
///     `ExpectationObservation` holds the expectation name,
///     holds flag and failure detail.
/// Why:
///     Both baseline workloads return this shared expectation record in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the scenario expectation helpers.
/// What:
///     `ALL_COMMITS_SUCCEED_NAME` names the success expectation and
///     `all_succeeded` builds it from attempt records.
/// Why:
///     Both baseline workloads require every attempt to exit zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-expectation-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// Import the mutable scenario ledger.
/// What:
///     `WorkloadLedger` records worktree writes,
///     staged paths,
///     finished attempts and auxiliary commands.
/// Why:
///     Baseline commands update the caller's ledger through the existing worker helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkloadLedger = { recordWorktree; recordStaged; addAttempt; addAuxiliary; snapshot };
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the attempt mode enum and finished attempt record.
/// What:
///     `AttemptMode` selects explicit or index commit arguments and
///     `AttemptRecord` is the finished ledger attempt.
/// Why:
///     The explicit baseline starts three explicit attempts and the index baseline one index attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptMode = 'amend' | 'explicit' | 'foreign' | 'index';
/// type AttemptRecord = { label; token; mode; selectedPaths; captured; outcome; ... };
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};
/// Import the worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts wrapper processes and runs real-Git queries.
/// Why:
///     Both workloads delegate every command to the injected process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the worker repository metadata trait.
/// What:
///     `ConcurrentWorkerRepository` supplies worktree,
///     branch,
///     real-Git path and environments.
/// Why:
///     Write,
///     capture and query helpers address the scenario repository through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerRepository } from './worker-repository';
/// ```
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the worktree read and write helpers.
/// What:
///     `read_worktree` reads current bytes and `write_worktree` writes or removes a path
///     while recording the harness intent in the ledger.
/// Why:
///     The baseline workloads produce and remove exact files through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWorktree, writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::{
    read_worktree,
    write_worktree,
};
/// Import the attempt launcher and wrapper command helper.
/// What:
///     `start_attempt` launches one commit attempt,
///     `StartedAttempt::finish` records it in the ledger and
///     `run_wrapper` runs one auxiliary wrapper command.
/// Why:
///     Baseline workloads perform their commits and staging through the worker boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWrapper, startAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::{
    run_wrapper,
    start_attempt,
};
/// Import the shared explicit attempt starter.
/// What:
///     `start_explicit_attempt` starts one explicit commit with empty extra environment and arguments.
/// Why:
///     The baseline and trace workloads share exactly this launch shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // startAttempt({ ...context, label, paths, mode: 'explicit' })
/// ```
use super::attempt::start_explicit_attempt;
/// Import the deterministic content generators.
/// What:
///     `edit_text` edits existing text lines and `synthesize_text` creates canonical text bytes.
/// Why:
///     Both baseline workloads write seeded canonical text into the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { editText, synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::{
    edit_text,
    synthesize_text,
};
/// Import the seeded random source.
/// What:
///     `SeededRandom` advances on direct draws and forks per path.
/// Why:
///     Explicit edit and synthesized added bytes consume the workload random in order,
///     while index rewrites fork one child per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the prepared file size constant.
/// What:
///     `FILE_BYTES` is the 400-byte target size the baseline workloads write.
/// Why:
///     The added file and the three index rewrite files use that target size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 400;
/// ```
use super::FILE_BYTES;
/// Import the ordered map type for empty extra wrapper environment and arguments.
/// What:
///     `BTreeMap` stores complete child environment variables in sorted order.
/// Why:
///     An index attempt passes an empty extra environment map to the launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// What:
///  Run the explicit-path modify,
///  add and delete baseline scenario.
/// Why:
///  The baseline proves three sequential explicit-path commits against the current build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run(context) {
///   const current = (await readWorktree({ repository, path: 'modified.txt' })).bytes ?? Buffer.from('x\n');
///   await writeWorktree({ ...context, path: 'modified.txt', bytes: editText({ random: context.random, current, added: 3, deleted: 2 }) });
///   const modify = await (await startAttempt({ ...context, label: 'modify', paths: ['modified.txt'], mode: 'explicit' })).finished;
///   await writeWorktree({ ...context, path: 'added.txt', bytes: synthesizeText({ random: context.random, size: FILE_BYTES }) });
///   await runWrapper({ ...context, label: 'add added.txt', args: ['add', '--', 'added.txt'], mustSucceed: true });
///   context.ledger.recordStaged({ path: 'added.txt', staged: true });
///   const add = await (await startAttempt({ ...context, label: 'add', paths: ['added.txt'], mode: 'explicit' })).finished;
///   await writeWorktree({ ...context, path: 'gone.txt' });
///   const remove = await (await startAttempt({ ...context, label: 'delete', paths: ['gone.txt'], mode: 'explicit' })).finished;
///   return [allSucceeded({ name: 'all-commits-succeed', attempts: [modify, add, remove] })];
/// }
/// ```
pub(crate) async fn run_explicit_commit(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &mut SeededRandom,
) -> Result<Vec<ExpectationObservation>, String> {
    // What: Read the current bytes of the modified path.
    // Why: The edit must start from the seeded file content the repository committed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = (await readWorktree({ repository, path: 'modified.txt' })).bytes ?? Buffer.from('x\n');
    // ```
    let current_path = read_worktree(repository, "modified.txt").await?;
    // What: Keep the read bytes or use the reference fallback text when the path is missing.
    // Why: `?? Buffer.from('x\n')` in TypeScript falls back only for absent bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const currentBytes = currentPath.bytes ?? Buffer.from('x\n');
    // ```
    let current_bytes: Vec<u8> = match current_path.bytes {
        Some(bytes) => bytes.0,
        None => b"x\n".to_vec(),
    };
    // What: Edit the current text with the seeded generator's direct state.
    // Why: The reference passes `context.random` directly so this draw advances the workload source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edited = editText({ random: context.random, current: currentBytes, added: 3, deleted: 2 });
    // ```
    let edited_bytes: Vec<u8> = match edit_text(
        &mut *random,
        current_bytes.as_slice(),
        3.0,
        2.0,
    ) {
        Ok(bytes) => bytes,
        Err(error) => return Err(error.to_string()),
    };
    // What: Write the edited bytes into the worktree and record them in the ledger.
    // Why: Later capture and observation read the bytes the harness wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'modified.txt', bytes: editedBytes });
    // ```
    write_worktree(
        repository,
        &mut *ledger,
        "modified.txt",
        Some(edited_bytes.as_slice()),
    )
    .await?;
    // What: Start and await the explicit modify commit attempt.
    // Why: The attempt captures the edited path and head before launching the wrapper commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modify = await (await startAttempt({ ...context, label: 'modify', paths: ['modified.txt'], mode: 'explicit' })).finished;
    // ```
    let modified_paths: Vec<String> = vec![String::from("modified.txt")];
    let modify_started = start_explicit_attempt(
        process,
        repository,
        "modify",
        modified_paths.as_slice(),
    )
    .await?;
    let modify_record: AttemptRecord = modify_started.finish(&mut *ledger).await?;
    // What: Synthesize the added file text from the advanced workload source.
    // Why: The reference calls synthesizeText with the same random object after editText.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const addedBytes = synthesizeText({ random: context.random, size: FILE_BYTES });
    // ```
    let added_bytes: Vec<u8> = match synthesize_text(&mut *random, FILE_BYTES) {
        Ok(bytes) => bytes,
        Err(error) => return Err(error.to_string()),
    };
    // What: Write the added path bytes into the worktree and ledger.
    // Why: The following add and explicit commit capture these bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'added.txt', bytes: addedBytes });
    // ```
    write_worktree(
        repository,
        &mut *ledger,
        "added.txt",
        Some(added_bytes.as_slice()),
    )
    .await?;
    // What: Stage the added path through the wrapper process boundary.
    // Why: The reference records the wrapper auxiliary and then the deliberate staged path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWrapper({ ...context, label: 'add added.txt', args: ['add', '--', 'added.txt'], mustSucceed: true });
    // ```
    let add_arguments: Vec<String> = vec![
        String::from("add"),
        String::from("--"),
        String::from("added.txt"),
    ];
    let _add_outcome = run_wrapper(
        process,
        repository,
        &mut *ledger,
        "add added.txt",
        add_arguments.as_slice(),
        true,
    )
    .await?;
    // What: Mark added.txt as deliberately left staged.
    // Why: Observation compares the real index with this recorded harness intent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.ledger.recordStaged({ path: 'added.txt', staged: true });
    // ```
    ledger.record_staged("added.txt", true);
    // What: Start and await the explicit add commit attempt.
    // Why: The attempt selects added.txt and records its captured bytes and outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const add = await (await startAttempt({ ...context, label: 'add', paths: ['added.txt'], mode: 'explicit' })).finished;
    // ```
    let added_paths: Vec<String> = vec![String::from("added.txt")];
    let add_started = start_explicit_attempt(
        process,
        repository,
        "add",
        added_paths.as_slice(),
    )
    .await?;
    let add_record: AttemptRecord = add_started.finish(&mut *ledger).await?;
    // What: Remove gone.txt from the worktree and record the deletion intent.
    // Why: The explicit delete attempt captures absent bytes for this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'gone.txt' });
    // ```
    write_worktree(repository, &mut *ledger, "gone.txt", None).await?;
    // What: Start and await the explicit delete commit attempt.
    // Why: The attempt records its absent capture and settled outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remove = await (await startAttempt({ ...context, label: 'delete', paths: ['gone.txt'], mode: 'explicit' })).finished;
    // ```
    let removed_paths: Vec<String> = vec![String::from("gone.txt")];
    let remove_started = start_explicit_attempt(
        process,
        repository,
        "delete",
        removed_paths.as_slice(),
    )
    .await?;
    let remove_record: AttemptRecord = remove_started.finish(&mut *ledger).await?;
    // What: Build and return the every-commit-succeeded expectation over the three attempts.
    // Why: The baseline holds only when all three attempt exits are zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts: [modify, add, remove] })];
    // ```
    let attempts: Vec<AttemptRecord> = vec![modify_record, add_record, remove_record];
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
///  Run the index baseline scenario.
/// Why:
///  It rewrites three paths,
///  stages two,
///  keeps the third edit unstaged and commits through index mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run(context) { ... }
/// ```
pub(crate) async fn run_index_commit(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &mut SeededRandom,
) -> Result<Vec<ExpectationObservation>, String> {
    // What: List the three seeded paths the scenario rewrites.
    // Why: Each path gets its own forked generator and synthesized text bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['one.txt', 'two.txt', 'tail.txt'];
    // ```
    let paths: [&str; 3] = ["one.txt", "two.txt", "tail.txt"];
    // What: Visit each path in repository rewrite order.
    // Why: Fork labels use the path text and writes target separate worktree files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(paths.map(async (path) => writeWorktree({ ...context, path, bytes: synthesizeText({ random: context.random.fork(path), size: FILE_BYTES }) })));
    // ```
    for path in paths {
        // What: Fork one independent seeded source named by this path.
        // Why: The reference forks per path without advancing the parent workload source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathRandom = context.random.fork(path);
        // ```
        let mut path_random: SeededRandom = random.fork(path);
        // What: Synthesize this path's canonical text bytes.
        // Why: Each rewritten path receives fresh seeded content of the target size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = synthesizeText({ random: pathRandom, size: FILE_BYTES });
        // ```
        let bytes: Vec<u8> = match synthesize_text(&mut path_random, FILE_BYTES) {
            Ok(value) => value,
            Err(error) => return Err(error.to_string()),
        };
        // What: Write the path bytes and record them in the ledger.
        // Why: The index capture later reads these worktree bytes through the stand-in index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeWorktree({ ...context, path, bytes });
        // ```
        write_worktree(
            repository,
            &mut *ledger,
            path,
            Some(bytes.as_slice()),
        )
        .await?;
    }
    // What: Stage one.txt and two.txt with one wrapper add command.
    // Why: The scenario leaves tail.txt as an unrelated unstaged edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWrapper({ ...context, label: 'add one two', args: ['add', '--', 'one.txt', 'two.txt'], mustSucceed: true });
    // ```
    let add_arguments: Vec<String> = vec![
        String::from("add"),
        String::from("--"),
        String::from("one.txt"),
        String::from("two.txt"),
    ];
    let _add_outcome = run_wrapper(
        process,
        repository,
        &mut *ledger,
        "add one two",
        add_arguments.as_slice(),
        true,
    )
    .await?;
    // What: Record both paths as deliberately staged in path order.
    // Why: Observation checks the real index against this deliberate staged set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['one.txt', 'two.txt'].forEach((path) => context.ledger.recordStaged({ path, staged: true }));
    // ```
    ledger.record_staged("one.txt", true);
    ledger.record_staged("two.txt", true);
    // What: Select one.txt and two.txt as the index attempt's expected paths.
    // Why: The attempt captures stage-zero index bytes for these selected paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected = ['one.txt', 'two.txt'];
    // ```
    let selected: Vec<String> = vec![String::from("one.txt"), String::from("two.txt")];
    // What: Build the empty extra environment and argument lists for the index attempt.
    // Why: The index mode adds only `--no-only` through the shared launcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = {};
    // const extraArgs = [];
    // ```
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    // What: Start the index-mode commit attempt through the shared launcher.
    // Why: The launcher captures index entries and head before starting the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await startAttempt({ ...context, label: 'index', paths: selected, mode: 'index' });
    // ```
    let started = start_attempt(
        process,
        repository,
        "index",
        selected.as_slice(),
        AttemptMode::Index,
        &environment,
        &extra_arguments,
    )
    .await?;
    // What: Await the index attempt and add its record to the ledger.
    // Why: The expectation reads the finished attempt outcome and label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptRecord = await attempt.finished;
    // ```
    let attempt_record: AttemptRecord = started.finish(&mut *ledger).await?;
    // What: Build and return the single-attempt success expectation.
    // Why: The baseline holds only when the index attempt exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts: [attemptRecord] })];
    // ```
    let attempts: Vec<AttemptRecord> = vec![attempt_record];
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}
