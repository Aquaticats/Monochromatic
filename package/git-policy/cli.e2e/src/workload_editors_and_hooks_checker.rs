//! What:
//!  Checker positive control workload:
//!  one landed commit followed by real-Git tampering.
//! Why:
//!  The scenario must plant the five violations that observation has to report,
//!  and it delegates normal changes to the existing commit and ledger helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkerPositiveControl run callback
//! ```

/// Import the shared expectation record and list types.
/// What:
///     `ExpectationObservation` is one named expectation and `Expectations` is the returned list.
/// Why:
///     The checker baseline reports the landed commit success expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// What:
/// `Expectations` is the named expectation list a workload answers.
/// Why:
/// the checker below judges a run and returns its expectations in this list.
use crate::concurrent_catalog_scenario_types::Expectations;

/// Import the ledger and attempt records.
/// What:
///     `WorkloadLedger` records harness writes and attempts,
/// and `AttemptRecord` holds the landed attempt.
/// Why:
///     The checker workload records its intended write but bypasses the ledger for tampering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
/// `AttemptMode` names how an attempt selected its content and `AttemptRecord` is the ledger's record of one finished attempt.
/// Why:
/// the checker reads the recorded attempts and their modes to reach its verdict.
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};

/// Import the live scenario repository.
/// What:
///     `ScenarioRepository` supplies the worktree,
/// common directory and repository metadata.
/// Why:
///     Tampering writes the worktree file and the stale lock under the common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the commit launch and settlement helpers.
/// What:
///     `start_attempt` starts the landed commit and `settle_service_work` waits for after-commit work.
/// Why:
///     The positive control lands one commit and waits before tampering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './worker-fixture.ts';
/// import { settleServiceWork } from './service-settle-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// What:
/// `ConcurrentWorkerProcess` is the injectable boundary that starts one wrapper commit.
/// Why:
/// the checker's scenarios launch worker commits through this boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `ConcurrentWorkerRepository` is the repository metadata trait a worker invocation reads.
/// Why:
/// the checker reads worktree,
/// branch and environments through it.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// What:
/// `settle_service_work` waits until a repository's outstanding service work has settled.
/// Why:
/// the checker waits for settlement after each scenario before it judges the ledger.
use crate::scenario_claim_settlement::settle_service_work;

/// Import the worktree writer.
/// What:
///     `write_worktree` writes bytes and records the harness intent in the ledger.
/// Why:
///     The landed file must be recorded so observation compares against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;

/// Import the seeded source and synthetic text generator.
/// What:
///     `SeededRandom` forks the `landed` and `tampered` sources,
/// and `synthesize_text` builds the 400-byte files.
/// Why:
///     Both files must replay from the scenario's workload source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
/// `synthesize_text` builds deterministic file bytes from a seeded source.
/// Why:
/// the checker's scenario files carry synthesized bytes sized from the case.
use crate::trace_replay_content::synthesize_text;

/// Import the real-Git checked command helper.
/// What:
///     `checked_git` runs real Git through the injected process boundary.
/// Why:
///     The seed blob read and tampering commands bypass the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use super::git_process::checked_git;

/// Import the wrapper's JavaScript-compatible trim.
/// What:
///     `trim_javascript` removes the trailing newline of the seed blob output.
/// Why:
///     The TypeScript reference calls `String.prototype.trim` on the blob ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await realGit(...)).trim()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// Import the path and label constants.
/// What:
///     The checker baselines name `a.txt`,
/// the `landed` label and 400-byte files.
/// Why:
///     The captured fixture pins these exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const FILE_BYTES = 400; const LANDED_LABEL = 'landed';
/// ```
use super::workload_editors_and_hooks_scenario_names::{
    FILE_BYTES,
    FIRST_PATH,
    LANDED_LABEL,
};

/// What:
///  Synthesize the 400-byte bytes of one forked source.
/// Why:
///  The landed and tampered files share the TypeScript size and error propagation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// synthesizeText({ random: context.random.fork(label), size: FILE_BYTES })
/// ```
fn synthesized_file(
    random: &SeededRandom,
    label: &str,
) -> Result<Vec<u8>, String> {
    let mut source: SeededRandom = random.fork(label);
    return synthesize_text(&mut source, FILE_BYTES)
        .map_err(|error| return error.to_string());
}

/// What:
///  Land one commit and tamper with its worktree,
///  index and stale lock through real Git.
/// Why:
///  Observation must report exactly the five violations the positive control plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seedBlob = (await realGit({ repository, args: ['rev-parse', 'HEAD:a.txt'] })).trim();
/// await writeWorktree({ ...context, path: 'a.txt', bytes: synthesizeText(...) });
/// const landed = await (await startAttempt({ ...context, label: 'landed', paths: ['a.txt'], mode: 'explicit' })).finished;
/// await settleServiceWork(context.repository.gitDir);
/// await writeFile(join(worktree, 'a.txt'), synthesizeText(...));
/// await realGit({ repository, args: ['commit', '--quiet', '--amend', '--no-edit', '--no-verify', '--', 'a.txt'] });
/// await realGit({ repository, args: ['update-index', '--cacheinfo', `100644,${seedBlob},a.txt`] });
/// await writeFile(join(commonDir, 'refs', 'heads', 'stale.lock'), '');
/// return [allSucceeded({ name: 'all-commits-succeed', attempts: [landed] })];
/// ```
pub(super) async fn run_checker_positive_control(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let seed_output: String = checked_git(
        repository,
        process,
        &["rev-parse", "HEAD:a.txt"],
    )
    .await?;
    let seed_blob: &str = trim_javascript(seed_output.as_str());
    let landed_bytes: Vec<u8> = synthesized_file(random, "landed")?;
    write_worktree(
        repository as &dyn ConcurrentWorkerRepository,
        ledger,
        FIRST_PATH,
        Some(landed_bytes.as_slice()),
    )
    .await?;
    let empty_environment = std::collections::BTreeMap::new();
    let no_extra_arguments: Vec<String> = Vec::new();
    let landed_paths: Vec<String> = vec![FIRST_PATH.to_owned()];
    let started = start_attempt(
        process,
        repository,
        LANDED_LABEL,
        landed_paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &no_extra_arguments,
    )
    .await?;
    let landed: AttemptRecord = started.finish(ledger).await?;
    let _unsettled = settle_service_work(repository.git_dir.as_path())
        .await
        .map_err(|error| return error.to_string())?;
    let tampered_bytes: Vec<u8> = synthesized_file(random, "tampered")?;
    std::fs::write(repository.worktree.join(FIRST_PATH), tampered_bytes)
        .map_err(|error| return error.to_string())?;
    let _amended: String = checked_git(
        repository,
        process,
        &[
            "commit",
            "--quiet",
            "--amend",
            "--no-edit",
            "--no-verify",
            "--",
            FIRST_PATH,
        ],
    )
    .await?;
    let cache_info: String = format!("100644,{seed_blob},{FIRST_PATH}");
    let _updated: String = checked_git(
        repository,
        process,
        &["update-index", "--cacheinfo", cache_info.as_str()],
    )
    .await?;
    let stale_lock = repository
        .common_dir
        .join("refs")
        .join("heads")
        .join("stale.lock");
    std::fs::write(stale_lock, "").map_err(|error| return error.to_string())?;
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        &[landed],
    )]);
}
