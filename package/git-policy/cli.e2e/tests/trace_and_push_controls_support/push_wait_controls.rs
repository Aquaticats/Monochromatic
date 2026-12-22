//! What:
//!  Running push-record wait controls for terminal records and empty work directories.
//! Why:
//!  A running observation checks terminal states before settlement,
//!  and a missing work directory is an empty state rather than a failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waitForPushRecord running cases from push-work-records.unit.test.ts
//! ```

/// Import the captured fixture readers and disposable repository builder.
/// What:
///     `push_and_claim_fixture`,
/// `materialize_repository` and `scratch_directory`
///     supply the typed case and its private directory.
/// Why:
///     Both running wait cases replay their captured setup and expected output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushAndClaimFixture, materializeRepository, scratchDirectory } from './fixture_cases.ts';
/// ```
use super::fixture_cases::{
    RunningWaitCase,
    materialize_repository,
    push_and_claim_fixture,
    scratch_directory,
};
/// Import the wait observation and outcome types.
/// What:
///     `PushRecordObservation::Running` supplies the settled callback and
///     `PushRecordWait` is the compared result.
/// Why:
///     These controls exercise the real wait function over both running branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForPushRecord } from './work-record-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_work_record_wait::{
    PushRecordObservation,
    PushRecordWait,
    wait_for_push_record_with,
};
/// Import a bounded wait duration for the test control.
/// What:
///     `Duration` expresses the short timeout and poll interval.
/// Why:
///     A broken wait must fail quickly instead of waiting the shipped sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout } from 'node:timers/promises';
/// ```
use std::time::Duration;

/// What:
///  Find one captured running wait case by its TypeScript name.
/// Why:
///  Each control names the exact case it proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testCase = fixture.runningWaitCases.find((item) => item.name === name);
/// ```
fn running_case_named(name: &str) -> RunningWaitCase {
    let fixture = push_and_claim_fixture();
    for test_case in fixture.running_wait_cases {
        if test_case.name == name {
            return test_case;
        }
    }
    panic!("the push wait fixture has case {name}");
}

/// What:
///  Run one captured running wait case and compare its output word.
/// Why:
///  Both controls share the same repository materialization and bounded wait call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForPushRecord({ repository, running: { isSettled: () => true } })).toBe(expected);
/// ```
fn run_case(test_case: &RunningWaitCase) {
    // What: Check the captured observation is the running settled variant.
    // Why: A fixture drift would hide the branch this control is meant to prove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.observation.kind).toBe('running');
    // expect(testCase.observation.settled).toBe(true);
    // ```
    assert_eq!(test_case.observation.kind, "running");
    assert!(test_case.observation.settled);
    // What: Create one private directory for this case.
    // Why: Cases must not share work records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("trace-push-wait-");
    // What: Materialize the captured branch and work files.
    // Why: The wait reads these disposable files through the shared reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { gitDir: root, branch: setup.branch };
    // ```
    let materialized = materialize_repository(
        root.path(),
        test_case.setup.branch.as_str(),
        test_case.setup.files.as_slice(),
    );
    let repository = materialized.repository();
    // What: Report the running process as settled before the wait polls.
    // Why: The terminal record must win over settlement while an empty directory settles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = { isSettled: () => true };
    // ```
    let settled = || -> bool {
        return true;
    };
    let observation = PushRecordObservation::Running {
        is_settled: &settled,
    };
    // What: Run the wait with a short deadline and one-millisecond poll.
    // Why: Correct cases resolve on the first check and a regression fails boundedly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = await waitForPushRecord({ repository, running });
    // ```
    let actual: PushRecordWait = wait_for_push_record_with(
        &repository,
        &observation,
        Duration::from_millis(250),
        Duration::from_millis(1),
    )
    .expect("the bounded push wait reads the disposable work directory");
    assert_eq!(actual.as_str(), test_case.output, "{}", test_case.name);
}

/// What:
///  Check that a running wait returns a current-branch terminal done record before settled.
/// Why:
///  Limiting the running search to pending records would return settled here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('counts one completed push on its branch and exposes duplicates across terminal states')
/// ```
#[test]
fn running_wait_returns_current_branch_done_record_before_settled() {
    let test_case =
        running_case_named("running wait sees a current branch done record before settled");
    run_case(&test_case);
    // What: Confirm the compared answer is the record word.
    // Why: The fixture pins that a done record is observed even while settled is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.output).toBe('record');
    // ```
    assert_eq!(test_case.output, "record");
    assert_eq!(test_case.setup.files.len(), 1);
    assert_eq!(test_case.setup.files[0].state, "done");
}

/// What:
///  Check that a running wait settles on an empty work directory.
/// Why:
///  Treating a missing work directory as an error or as a record changes this verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('counts one completed push on its branch and exposes duplicates across terminal states')
/// ```
#[test]
fn running_wait_settles_on_empty_work_directory() {
    let test_case = running_case_named("running wait settles on an empty work directory");
    run_case(&test_case);
    // What: Confirm the compared answer is the settled word.
    // Why: An empty work directory has no record and the client has settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.output).toBe('settled');
    // ```
    assert_eq!(test_case.output, "settled");
    assert!(test_case.setup.files.is_empty());
}
