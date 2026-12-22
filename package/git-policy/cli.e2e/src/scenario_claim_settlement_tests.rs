//! What:
//!  Captured-fixture controls for settlement waits,
//!  claim recovery observation and the lease budget guard.
//! Why:
//!  The TypeScript cases pin staging-file filtering,
//!  outstanding record order,
//!  state transitions,
//!  rejected directory reads,
//!  claimed holder tokens and recorded recovery tries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // service-settle.unit.test.ts and the claim-recovery parts of push-work-records.unit.test.ts
//! ```

/// Import the typed fixture readers and disposable repository builder.
/// What:
///     `claim_settlement_fixture`,
/// `scratch_directory`,
/// `scenario_repository` and the typed case records
///     carry the committed TypeScript oracle into these tests.
/// Why:
///     Tests replay the captured bytes instead of rebuilding untyped JSON expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForServiceWork } from './service-settle-fixture.ts';
/// ```
#[path = "scenario_claim_settlement_fixture.rs"]
mod fixture;

/// Import the names used from the fixture reader.
/// What:
///     The listed fixture types and helper functions describe every captured case.
/// Why:
///     Test bodies name their case records directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = JSON.parse(...);
/// ```
use fixture::{
    ClaimSettlementFixture,
    RejectionCase,
    TransitionStep,
    claim_settlement_fixture,
    scenario_repository,
    scratch_directory,
    write_files,
    write_record,
};

/// Import the production functions and constants under test.
/// What:
///     The parent module exports the waits,
/// claim recovery functions,
/// constants and lease guard.
/// Why:
///     The tests compare the Rust implementation with the captured TypeScript cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForServiceWork, settleServiceWork } from './service-settle-fixture.ts';
/// ```
use super::{
    CLAIMED_KINDS,
    ClaimsAtKill,
    DONE,
    POLL_MILLISECONDS,
    SETTLE_DEADLINE_MILLISECONDS,
    claim_recovery_budget_fits,
    claims_at_kill,
    claims_run_expectation,
    is_staging_name,
    settle_service_work,
    wait_for_service_work_with,
};

/// Import the live push id builder for a captured-id consistency check.
/// What:
///     `push_record_id` computes the branch-suffixed push work item id.
/// Why:
///     The fixture records ids that the live work-record reader must produce identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushRecordId } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::push_record_id;

/// Import the scenario timeout for the lease bounds control.
/// What:
///     `SCENARIO_TIMEOUT_MS` is the scenario runner's workload timeout in milliseconds.
/// Why:
///     The settlement wait and claim recovery budget must fit inside one scenario run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCENARIO_TIMEOUT_MS } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::SCENARIO_TIMEOUT_MS;

/// Import the wrapper's claim lease for the settlement deadline control.
/// What:
///     `CLAIM_LEASE` is the duration a dead service's claim stays unreachable.
/// Why:
///     The default settlement wait must end before the lease permits recovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // read CLAIM_LEASE from the wrapper source
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;

/// Import the wrapper's errno name table.
/// What:
///     `errno_of` maps a Linux errno number to its uppercase POSIX code name.
/// Why:
///     Captured rejection rows compare the Node error code with the Rust error's errno name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code // 'ENOTDIR'
/// ```
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_errno_and_reason_words_a_status_line_carries::probe_errno_names::errno_of;

/// Import standard I/O,
/// filesystem and path types for the tests.
/// What:
///     `io` carries the production result type,
/// `fs` creates and renames work files and `Path` borrows directories.
/// Why:
///     The non-pure waits and state transitions run against disposable real directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rename } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

/// What:
///  Build the path of one work state directory.
/// Why:
///  Transition steps rename files between the fixed state folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(gitDir, 'monochromatic-git-policy-cli', 'work', state)
/// ```
fn work_directory(
    git_dir: &Path,
    state: &str,
) -> PathBuf {
    // What: Join the service's fixed work folder with the state name.
    // Why: Every state directory shares the same parent path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(gitDir, 'monochromatic-git-policy-cli', 'work', state);
    // ```
    return git_dir
        .join("monochromatic-git-policy-cli")
        .join("work")
        .join(state);
}

/// What:
///  Run the settlement wait with zero timeout and zero poll pause.
/// Why:
///  Captured deadline-zero cases need no real delay and still observe one directory read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForServiceWork({ gitDir, deadlineMilliseconds: 0 })
/// ```
async fn zero_wait(git_dir: &Path) -> io::Result<Vec<String>> {
    // What: Call the wait with both durations zero.
    // Why: The loop sleeps for zero time, reads once and checks the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await waitForServiceWorkWith({ gitDir, timeout: 0, poll: 0 });
    // ```
    return wait_for_service_work_with(git_dir, Duration::ZERO, Duration::ZERO).await;
}

/// What:
///  Read the conversion of the wrapper's lease duration to whole milliseconds.
/// Why:
///  The lease guard and the settlement deadline control compare millisecond counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaseMs = Number(CLAIM_LEASE_MS);
/// ```
fn library_claim_lease_milliseconds() -> u64 {
    // What: Match the duration conversion result.
    // Why: The wrapper's lease is well inside the `u64` millisecond range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(CLAIM_LEASE_MS);
    // ```
    return match u64::try_from(CLAIM_LEASE.as_millis()) {
        Ok(value) => value,
        Err(_) => panic!("the wrapper claim lease fits u64 milliseconds"),
    };
}

/// What:
///  Check the fixture metadata and constants against the production declarations.
/// Why:
///  A drift between the captured TypeScript fixture and the Rust port must fail first here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(SCRATCH_TREE_ABANDONED_AFTER_MS).toBe(captured);
/// ```
#[test]
fn settlement_constants_and_capture_metadata_match() {
    // What: Read the committed fixture document.
    // Why: Every control below compares against the captured oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    // What: Check the schema version was captured.
    // Why: A fixture with no version would not state its reader contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.schemaVersion).toBe(1);
    // ```
    assert!(captured.schema_version >= 1);
    // What: Check the captured source names one revision per captured file.
    // Why: The oracle must name every TypeScript file it froze.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of fixture.source.files) expect(fixture.source.fileRevisions[file]).toBeDefined();
    // ```
    assert!(!captured.source.revision.is_empty());
    assert_eq!(
        captured.source.files.len(),
        captured.source.file_revisions.len()
    );
    for file in &captured.source.files {
        assert!(
            captured.source.file_revisions.contains_key(file),
            "{file}"
        );
    }
    // What: Check the capture declares its normalization limits.
    // Why: An undocumented normalization would be a hidden difference between implementations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.normalization.normalizedFields).toEqual([]);
    // ```
    assert!(captured.normalization.normalized_fields.is_empty());
    assert!(!captured.normalization.note.is_empty());
    // What: Compare the wait interval and default deadline constants.
    // Why: The Rust defaults must equal the captured TypeScript values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(POLL_MILLISECONDS).toBe(fixture.constants.POLL_MILLISECONDS);
    // ```
    assert_eq!(captured.constants.poll_milliseconds, POLL_MILLISECONDS);
    assert_eq!(
        captured.constants.settle_deadline_milliseconds,
        SETTLE_DEADLINE_MILLISECONDS
    );
    // What: Compare the claimed kinds and done state name.
    // Why: Claim recovery visits exactly these kinds and checks this finished state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CLAIMED_KINDS).toEqual(fixture.constants.CLAIMED_KINDS);
    // ```
    let captured_kinds: Vec<&str> = captured
        .constants
        .claimed_kinds
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(captured_kinds, CLAIMED_KINDS);
    assert_eq!(captured.constants.done, DONE);
    // What: Check the captured push id matches the live work-record builder.
    // Why: The claim recovery cases use the live branch-suffixed id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pushRecordId({ branch, commit })).toBe(fixture.ids.pushRecordId);
    // ```
    assert_eq!(
        push_record_id(
            captured.ids.branch.as_str(),
            captured.ids.commit.as_str(),
        ),
        captured.ids.push_record_id
    );
    // What: Check the captured maintenance id names the commit and kind.
    // Why: The maintenance item id is derived from the claimed kind and commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(`${kind}-${commit}`).toBe(fixture.ids.maintenanceRecordId);
    // ```
    assert_eq!(
        format!("{}-{}", CLAIMED_KINDS[1], captured.ids.commit),
        captured.ids.maintenance_record_id
    );
    // What: Check the captured holder token names the claim suffix used in the cases.
    // Why: A missing token would make captured claim file names ambiguous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.ids.holderToken.length).toBeGreaterThan(0);
    // ```
    assert!(!captured.ids.holder_token.is_empty());
}

/// What:
///  Compare the staging predicate with every captured candidate.
/// Why:
///  The predicate decides whether a killed writer's partial file is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of fixture.isStagingName) expect(isStagingName(c.name)).toBe(c.output.length === 0);
/// ```
#[test]
fn staging_predicate_matches_captured_candidates() {
    // What: Read the committed fixture document.
    // Why: The candidate names and expected reports are captured from TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.is_staging_name {
        // What: Predict whether the wait reports the candidate as a record.
        // Why: An ignored staging name yields an empty output, while a published name is reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(isStagingName(c.name)).toBe(c.output.length === 0);
        // ```
        let ignored: bool = test_case.output.is_empty();
        assert_eq!(
            is_staging_name(test_case.name.as_str()),
            ignored,
            "{}",
            test_case.name
        );
    }
}

/// What:
///  Replay every captured waitForServiceWork case over disposable directories.
/// Why:
///  Staging filtering,
///  absent directories and state order must match TypeScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForServiceWork({ gitDir, deadlineMilliseconds })).toEqual(expected);
/// ```
#[tokio::test]
async fn wait_for_service_work_cases_match_capture() {
    // What: Read the committed fixture document.
    // Why: Each case names its files, deadline and expected output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.wait_for_service_work {
        // What: Create one disposable directory for this case.
        // Why: Cases must not share work files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-wait-");
        write_files(root.path(), &test_case.files);
        // What: Wait with the captured deadline and a zero poll pause.
        // Why: The expected results need no wall-clock delay in the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await waitForServiceWork({ gitDir: root.path, deadlineMilliseconds });
        // ```
        let actual: Vec<String> = wait_for_service_work_with(
            root.path(),
            Duration::from_millis(test_case.deadline_milliseconds),
            Duration::ZERO,
        )
        .await
        .expect("the captured wait case reads");
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Replay every captured staging candidate through the public wait.
/// Why:
///  The staging predicate is private in TypeScript,
///  so its captured cases observe the public result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForServiceWork({ gitDir, deadlineMilliseconds: 0 })).toEqual(c.output);
/// ```
#[tokio::test]
async fn staging_candidates_through_wait_match_capture() {
    // What: Read the committed fixture document.
    // Why: The candidate names and expected reports are captured from TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.is_staging_name {
        // What: Create one disposable directory per candidate.
        // Why: The wait must see only this one pending entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-staging-");
        write_record(
            root.path(),
            "pending",
            test_case.name.as_str(),
            "{\"tries\":0}\n",
        );
        // What: Wait once with a zero deadline.
        // Why: The returned list says whether the entry was treated as a record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await waitForServiceWork({ gitDir: root.path, deadlineMilliseconds: 0 });
        // ```
        let actual: Vec<String> = zero_wait(root.path())
            .await
            .expect("the staging candidate wait reads");
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Replay every captured state transition sequence and compare each wait result.
/// Why:
///  Moving one record across states exercises the non-pure directory reads and filtering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const step of c.steps) expect(await waitForServiceWork(...)).toEqual(step.output);
/// ```
#[tokio::test]
async fn state_transition_cases_match_capture() {
    // What: Read the committed fixture document.
    // Why: Each transition names its initial files and ordered steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for transition in &captured.state_transitions {
        // What: Create one disposable directory for this transition.
        // Why: Each transition changes its own work files between waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-transition-");
        write_files(root.path(), &transition.initial_files);
        for step in &transition.steps {
            // What: Apply the captured action before the wait.
            // Why: Each captured output describes the directory after that action.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (step.action === 'rename') await rename(from, to);
            // ```
            apply_transition_step(root.path(), step);
            // What: Choose the captured deadline or zero when absent.
            // Why: Every step in the capture states its deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const deadline = step.deadlineMilliseconds ?? 0;
            // ```
            let deadline_milliseconds: u64 =
                step.deadline_milliseconds.unwrap_or_default();
            // What: Run the wait after the action.
            // Why: The output must reflect the files as changed by the step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const actual = await waitForServiceWork({ gitDir: root.path, deadlineMilliseconds });
            // ```
            let actual: Vec<String> = wait_for_service_work_with(
                root.path(),
                Duration::from_millis(deadline_milliseconds),
                Duration::ZERO,
            )
            .await
            .expect("the transition wait reads");
            assert_eq!(
                actual, step.output,
                "{} ({})",
                transition.name, step.action
            );
        }
    }
}

/// What:
///  Apply one captured transition action to a disposable Git directory.
/// Why:
///  The transition test replays writes and renames without any shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (step.action === 'write') await writeRecord(...);
/// if (step.action === 'rename') { await mkdir(...); await rename(...); }
/// ```
fn apply_transition_step(
    git_dir: &Path,
    step: &TransitionStep,
) {
    // What: Match the captured action word.
    // Why: Wait performs no file change, while write and rename change the work directories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (step.action) { ... }
    // ```
    match step.action.as_str() {
        "wait" => {}
        "write" => {
            // What: Require the file record of a write action.
            // Why: The capture names the state, entry name and content to write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = step.file!;
            // ```
            let file = step
                .file
                .as_ref()
                .expect("a write transition step names its file");
            write_record(
                git_dir,
                file.state.as_str(),
                file.name.as_str(),
                file.content.as_str(),
            );
        }
        "rename" => {
            // What: Require source and destination placements of a rename action.
            // Why: The capture records the state directories and names moved between them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = step.from!; const to = step.to!;
            // ```
            let from = step
                .from
                .as_ref()
                .expect("a rename transition step names its source");
            let to = step
                .to
                .as_ref()
                .expect("a rename transition step names its destination");
            // What: Build the source file path.
            // Why: Rename reads from the recorded state directory and name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = join(workDirectory(gitDir, from.state), from.name);
            // ```
            let source: PathBuf = work_directory(git_dir, from.state.as_str()).join(from.name.as_str());
            // What: Build the destination directory and file path.
            // Why: The destination state directory may not exist yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const destinationDirectory = workDirectory(gitDir, to.state);
            // const destination = join(destinationDirectory, to.name);
            // ```
            let destination_directory: PathBuf = work_directory(git_dir, to.state.as_str());
            fs::create_dir_all(destination_directory.as_path())
                .expect("the destination state directory is created");
            let destination: PathBuf = destination_directory.join(to.name.as_str());
            // What: Move the work file to its destination state.
            // Why: The wait must observe the record under its new state and name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await rename(source, destination);
            // ```
            fs::rename(source.as_path(), destination.as_path())
                .expect("the transition work file is renamed");
        }
        other => {
            // What: Refuse an action word the capture script never produced.
            // Why: Silently skipping an unknown action would hide a broken fixture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unknown transition action ${other}`);
            // ```
            panic!("unknown transition action {other}");
        }
    }
}

/// What:
///  Check that a non-directory work state path rejects both wait entry points.
/// Why:
///  An unreadable work directory must surface as an error instead of a false settled result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(waitForServiceWork(...)).rejects.toMatchObject({ code: 'ENOTDIR' });
/// ```
#[tokio::test]
async fn non_directory_state_paths_reject_captured_cases() {
    // What: Read the committed fixture document.
    // Why: The rejection cases name the blocked state and expected Node error code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.rejection_paths {
        // What: Create a disposable directory with a regular file in place of one state.
        // Why: Reading that state path reports ENOTDIR just as in the capture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(join(workDirectory, blockedState), 'not a directory');
        // ```
        let root = scratch_directory("scenario-claim-settlement-rejected-");
        let work: PathBuf = root
            .path()
            .join("monochromatic-git-policy-cli")
            .join("work");
        fs::create_dir_all(work.as_path()).expect("the work directory is created");
        fs::write(work.join(test_case.blocked_state.as_str()), "not a directory")
            .expect("the blocked state path is written as a file");
        // What: Run the zero-deadline wait and require its rejection.
        // Why: The captured case records a rejected call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await expect(waitForServiceWork(...)).rejects.toBeDefined();
        // ```
        let wait_error: io::Error = zero_wait(root.path())
            .await
            .expect_err("the non-directory state rejects the wait");
        assert_rejection_code(&wait_error, test_case);
        // What: Check a rejected captured row carries no resolved output.
        // Why: The reference rejected instead of settling with a record list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(c.output).toBeUndefined();
        // ```
        assert!(test_case.output.is_none(), "{}", test_case.name);
        // What: Run the default settle wait and require the same rejection.
        // Why: Both waits share the directory reads and must not settle falsely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await expect(settleServiceWork(gitDir)).rejects.toBeDefined();
        // ```
        let settle_error: io::Error = settle_service_work(root.path())
            .await
            .expect_err("the non-directory state rejects the settle wait");
        assert_rejection_code(&settle_error, test_case);
    }
}

/// What:
///  Compare one I/O error's errno name with a captured rejection row.
/// Why:
///  TypeScript errors carry a `code` string while Rust errors carry an errno number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.code).toBe(c.errorCode);
/// ```
fn assert_rejection_code(
    error: &io::Error,
    test_case: &RejectionCase,
) {
    // What: State the captured row was rejected and names its Node error class.
    // Why: The capture has only rejected rows with a Node Error name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(c.rejected).toBe(true);
    // ```
    assert!(test_case.rejected, "{}", test_case.name);
    assert!(
        test_case.error_name.is_some() || !test_case.rejected,
        "{}",
        test_case.name
    );
    // What: Translate the Rust errno number to the POSIX code name.
    // Why: The fixture stores the Node code string, not the number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actualCode = errnoName(error.errno);
    // ```
    let actual_code: Option<String> = match error.raw_os_error() {
        Some(number) => errno_of(number).map(str::to_owned),
        None => None,
    };
    assert_eq!(
        actual_code.as_deref(),
        test_case.error_code.as_deref(),
        "{}",
        test_case.name
    );
}

/// What:
///  Replay every captured settleServiceWork case with the production defaults.
/// Why:
///  The default wait must settle absent and staging-only work directories with an empty list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await settleServiceWork(gitDir)).toEqual(c.output);
/// ```
#[tokio::test]
async fn settle_service_work_cases_match_capture() {
    // What: Read the committed fixture document.
    // Why: Each case names its files and expected settled list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.settle_service_work {
        // What: Create one disposable directory and write its captured files.
        // Why: The production wait must observe only this case's work records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-settle-");
        write_files(root.path(), &test_case.files);
        // What: Call the default settle wait.
        // Why: This exercises the production deadline and poll wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await settleServiceWork(root.path);
        // ```
        let actual: Vec<String> = settle_service_work(root.path())
            .await
            .expect("the captured settle case reads");
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Replay every captured claimsAtKill case against a live scenario repository record.
/// Why:
///  Claimed ids,
///  the push expectation and holder-token detail must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await claimsAtKill({ repository, commit })).toEqual(expected);
/// ```
#[test]
fn claims_at_kill_cases_match_capture() {
    // What: Read the committed fixture document.
    // Why: Each case names its work records and complete output record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.claims_at_kill {
        // What: Create one disposable repository and write its work records.
        // Why: Each case observes a fresh service work directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-kill-");
        let git_dir: PathBuf = root.path().to_path_buf();
        write_files(git_dir.as_path(), &test_case.files);
        // What: Build the live scenario repository around that Git directory.
        // Why: The production function accepts the live repository type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repository = { gitDir, branch: c.branch };
        // ```
        let repository = scenario_repository(git_dir, test_case.branch.as_str());
        // What: Observe what the killed service held.
        // Why: The claimed ids and expectation are the captured output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await claimsAtKill({ repository, commit: c.commit });
        // ```
        let actual: ClaimsAtKill = claims_at_kill(&repository, test_case.commit.as_str())
            .expect("the captured kill case reads");
        assert_eq!(actual.claimed, test_case.output.claimed, "{}", test_case.name);
        assert_eq!(
            actual.expectation, test_case.output.expectation,
            "{}",
            test_case.name
        );
    }
}

/// What:
///  Replay every captured claimsRunExpectation case against a live scenario repository record.
/// Why:
///  Settlement state,
///  single-placement rule and recovery tries must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await claimsRunExpectation({ repository, commit, claimed })).toEqual(expected);
/// ```
#[test]
fn claims_run_expectation_cases_match_capture() {
    // What: Read the committed fixture document.
    // Why: Each case names its work records, claimed ids and complete expectation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let captured: ClaimSettlementFixture = claim_settlement_fixture();
    for test_case in &captured.claims_run_expectation {
        // What: Create one disposable repository and write its work records.
        // Why: Each case observes the successor's settled work directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using root = await mkdtempDisposable(...);
        // ```
        let root = scratch_directory("scenario-claim-settlement-run-");
        let git_dir: PathBuf = root.path().to_path_buf();
        write_files(git_dir.as_path(), &test_case.files);
        // What: Build the live scenario repository around that Git directory.
        // Why: The production function accepts the live repository type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repository = { gitDir, branch: c.branch };
        // ```
        let repository = scenario_repository(git_dir, test_case.branch.as_str());
        // What: Check the successor's settlement expectation.
        // Why: The captured holds flag and detail sentence pin the recovery rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = await claimsRunExpectation({ repository, commit: c.commit, claimed: c.claimed });
        // ```
        let actual = claims_run_expectation(
            &repository,
            test_case.commit.as_str(),
            test_case.claimed.as_slice(),
        )
        .expect("the captured run case reads");
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Check the waiting loop keeps polling until the deadline and settles when records leave.
/// Why:
///  The captured cases use a zero deadline,
///  so this proves the bounded loop with a real timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForServiceWorkWith({ gitDir, timeout, poll })).toEqual(expected);
/// ```
#[tokio::test]
async fn wait_with_timeout_reports_leftovers_then_settles() {
    // What: Create one disposable directory with a single pending record.
    // Why: The record keeps the wait open until the deadline passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("scenario-claim-settlement-timeout-");
    let name: String = String::from("maintenance-timeout-case");
    write_record(root.path(), "pending", name.as_str(), "{\"tries\":0}\n");
    // What: Use one-millisecond timeout and poll bounds.
    // Why: The wait must run its real loop without a long delay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timeout = 1; const poll = 1;
    // ```
    let timeout: Duration = Duration::from_millis(1);
    let poll: Duration = Duration::from_millis(1);
    // What: Run the wait while the record remains.
    // Why: The deadline passes and the record is reported as outstanding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftover = await waitForServiceWorkWith({ gitDir: root.path, timeout, poll });
    // ```
    let leftover: Vec<String> = wait_for_service_work_with(root.path(), timeout, poll)
        .await
        .expect("the timed wait reads while the record remains");
    let expected_leftover: Vec<String> = vec![format!("pending/{name}")];
    assert_eq!(leftover, expected_leftover);
    // What: Move the record into the done state.
    // Why: A finished record must no longer keep the wait open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rename(pending, done);
    // ```
    let done_directory: PathBuf = work_directory(root.path(), DONE);
    fs::create_dir_all(done_directory.as_path()).expect("the done state directory is created");
    fs::rename(
        work_directory(root.path(), "pending").join(name.as_str()),
        done_directory.join(name.as_str()),
    )
    .expect("the pending record moves into done");
    // What: Run the wait again after the record settled.
    // Why: The loop returns an empty list as soon as nothing is outstanding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settled = await waitForServiceWorkWith({ gitDir: root.path, timeout, poll });
    // ```
    let settled: Vec<String> = wait_for_service_work_with(root.path(), timeout, poll)
        .await
        .expect("the timed wait reads after settlement");
    assert!(settled.is_empty());
}

/// What:
///  Check the claim recovery budget guard accepts only budgets between lease and timeout.
/// Why:
///  A lowered budget must fail the guard,
///  and the settlement wait must stay shorter than the lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(CLAIM_RECOVERY_BUDGET_MS).toBeGreaterThan(lease);
/// expect(CLAIM_RECOVERY_BUDGET_MS).toBeLessThan(SCENARIO_TIMEOUT_MS);
/// ```
#[test]
fn claim_recovery_budget_guard_and_settlement_deadline_fit_the_lease() {
    // What: Read the wrapper's claim lease in milliseconds.
    // Why: The guard and the settlement deadline control compare against the live lease.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lease = await serviceClaimLease();
    // ```
    let lease_milliseconds: u64 = library_claim_lease_milliseconds();
    // What: Choose an allowed budget halfway between the lease and the scenario timeout.
    // Why: The midpoint satisfies both strict bounds without a hard-coded budget value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowed = lease + Math.floor((SCENARIO_TIMEOUT_MS - lease) / 2);
    // ```
    let allowed_budget: u64 =
        lease_milliseconds + (SCENARIO_TIMEOUT_MS - lease_milliseconds) / 2;
    assert!(claim_recovery_budget_fits(
        allowed_budget,
        SCENARIO_TIMEOUT_MS
    ));
    // What: Check budgets lowered to or below the lease are rejected.
    // Why: A restarted service cannot recover a claim before its lease ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(guard(lease)).toBe(false);
    // expect(guard(lease - 1)).toBe(false);
    // ```
    assert!(!claim_recovery_budget_fits(
        lease_milliseconds,
        SCENARIO_TIMEOUT_MS
    ));
    assert!(!claim_recovery_budget_fits(
        lease_milliseconds - 1,
        SCENARIO_TIMEOUT_MS
    ));
    // What: Check budgets at or above the scenario timeout are rejected.
    // Why: The recovery wait must leave room inside one scenario run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(guard(SCENARIO_TIMEOUT_MS)).toBe(false);
    // expect(guard(SCENARIO_TIMEOUT_MS + 1)).toBe(false);
    // ```
    assert!(!claim_recovery_budget_fits(
        SCENARIO_TIMEOUT_MS,
        SCENARIO_TIMEOUT_MS
    ));
    assert!(!claim_recovery_budget_fits(
        SCENARIO_TIMEOUT_MS + 1,
        SCENARIO_TIMEOUT_MS
    ));
    // What: Check the settlement wait ends before the lease and the scenario timeout.
    // Why: A killed service's claim becomes recoverable only after the lease,
    //  so the default settlement wait is shorter than the lease by design.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SETTLE_DEADLINE_MILLISECONDS).toBeLessThan(lease);
    // expect(SETTLE_DEADLINE_MILLISECONDS).toBeLessThan(SCENARIO_TIMEOUT_MS);
    // ```
    assert!(SETTLE_DEADLINE_MILLISECONDS < lease_milliseconds);
    // What: Check the default settlement deadline fits inside the scenario timeout at compile time.
    // Why: Both values are declarations, so clippy asks for the constant comparison in a const block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SETTLE_DEADLINE_MILLISECONDS).toBeLessThan(SCENARIO_TIMEOUT_MS);
    // ```
    const {
        assert!(SETTLE_DEADLINE_MILLISECONDS < SCENARIO_TIMEOUT_MS)
    };
}
