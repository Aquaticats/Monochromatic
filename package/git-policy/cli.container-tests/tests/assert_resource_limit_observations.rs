//! What:
//!  Controls the production gate peak recorder's process-reader path and count against the
//!  captured TypeScript observation,
//!  and reads a disposable fixture scope with this test process.
//! Why:
//!  The TypeScript peak test wrote `cgroup.procs` into each role's scope and read it back,
//!  so the Rust test must assert the role scope path and named-process limit production passes
//!  rather than trusting an injected reader that ignores both arguments.

/// Import the shared fixture readers and scope writers.
mod assert_resource_limit_observations_support;

/// Import the peak recorder and its outcome and recording types.
use git_policy_cli_container_tests::gate_measurements_peaks_recording::record_gate_container_peaks_with;
/// Import the named process limit alongside the recording types.
use git_policy_cli_container_tests::gate_measurements_peaks_types::{
    GatePeakOutcome,
    GatePeakRecording,
    NAMED_PROCESSES_PER_SAMPLE,
};
/// Import the production process reader and its record type.
use git_policy_cli_container_tests::gate_measurements_processes::{
    ContainerProcess,
    container_processes,
};
/// Import the gate container role type.
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
/// Import the shared fixture helpers.
use assert_resource_limit_observations_support::{
    fixture_cases,
    materialize_path,
    parsed_lines,
    target_scratch,
    write_fixture_run,
    write_scope_files,
};
/// Import filesystem write and rename calls for the fixture scope.
use std::fs;
/// Import the input/output result type of the injected process reader.
use std::io;
/// Import path types naming each role's fixture scope.
use std::path::{
    Path,
    PathBuf,
};

/// The fixture poll interval in milliseconds,
/// matching the captured TypeScript test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureIntervalMilliseconds = 20;
/// ```
const FIXTURE_INTERVAL_MILLISECONDS: u64 = 20;

/// The fixture deadline as a multiple of its poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureDeadlinePolls = 200;
/// ```
const FIXTURE_DEADLINE_POLLS: u64 = 200;

/// Build a scripted clock that advances by one second per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let value = 1_000_000; return () => { const current = value; value += 1_000; return current; };
/// ```
fn scripted_clock() -> impl FnMut() -> u64 {
    let mut value: u64 = 1_000_000;
    // What: The closure captures `value` and returns it before incrementing, matching the
    // TypeScript scripted clock used by the gate measurement fixture tests.
    // Why: The recorder asks the clock once per poll and once for its deadline check, so a
    // deterministic clock keeps both role reads inside the process interval on the first poll.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return () => { const current = value; value += 1_000; return current; };
    // ```
    return move || -> u64 {
        let current: u64 = value;
        value += 1_000;
        return current;
    };
}

#[test]
fn samples_both_containers_passing_each_scope_path_and_named_process_limit() {
    // What: `fixture` holds the captured TypeScript observation this control compares against.
    // Why: Reading the expected paths and process limit from the committed fixture keeps the
    // control tied to the TypeScript capture rather than to a repeated literal in the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('cases.json', 'utf8'));
    // ```
    let fixture = fixture_cases();
    // What: `case` is the peak process-reader section of the fixture document.
    // Why: The section names both container IDs, the account, the expected scope paths and the
    // expected count the production reader is asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const peakCase = fixture.peakProcessReads;
    // ```
    let case = &fixture["peakProcessReads"];
    // What: `suite_id` and `clippy_id` are the container IDs the fixture's role scopes carry.
    // Why: The evidence ID files and the expected scope paths must name the same containers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suiteId = peakCase.suiteId; const clippyId = peakCase.clippyId;
    // ```
    let suite_id: &str = case["suiteId"].as_str().expect("suite ID is a string");
    let clippy_id: &str = case["clippyId"].as_str().expect("clippy ID is a string");
    // What: `user_id` is the fixture account whose user manager owns the container scopes.
    // Why: The production scope path includes the account, so the fixture must pass the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const userId = peakCase.userId;
    // ```
    let user_id: u32 = u32::try_from(case["userId"].as_u64().expect("user ID is a number"))
        .expect("fixture user ID fits u32");
    // What: `expected_count` is the process count the captured TypeScript observation expects.
    // Why: Asserting it against the named Rust constant proves the fixture still describes the
    // limit production uses before the recorded closure calls are checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedCount = peakCase.expectedCount;
    // ```
    let expected_count: usize =
        usize::try_from(case["expectedCount"].as_u64().expect("expected count is a number"))
            .expect("fixture expected count fits usize");
    assert_eq!(
        expected_count, NAMED_PROCESSES_PER_SAMPLE,
        "fixture captures the named process limit production uses"
    );
    // What: `tree` is a disposable fixture tree under the package target folder.
    // Why: The recorder reads and renames fixture scopes without touching host state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = await mkdtemp(join(destination, 'peak-reads-'));
    // ```
    let tree = target_scratch("peak-reads-");
    // What: `log_path` is the gate log naming the fixture evidence directory.
    // Why: The recorder finds both container ID files from this log's evidence line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = await fixtureRun({ tree: tree.path });
    // ```
    let log_path: PathBuf = write_fixture_run(tree.path(), suite_id, clippy_id);
    // What: `root` is the disposable cgroup hierarchy root the fixture scopes live under.
    // Why: The fixture's expected scope paths replace their `<root>` token with this directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(tree.path, 'cgroup');
    // ```
    let root: PathBuf = tree.path().join("cgroup");
    // What: `suite_scope` and `clippy_scope` are the two expected role scope directories.
    // Why: Production must pass exactly these paths to its process reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suiteScope = scopeOf({ root, containerId: suiteId });
    // const clippyScope = scopeOf({ root, containerId: clippyId });
    // ```
    let suite_scope: PathBuf = materialize_path(
        case["expectedScopes"]["suite"]
            .as_str()
            .expect("suite scope template is a string"),
        root.as_path(),
    );
    let clippy_scope: PathBuf = materialize_path(
        case["expectedScopes"]["clippy"]
            .as_str()
            .expect("clippy scope template is a string"),
        root.as_path(),
    );
    // What: The scope file writes create the complete memory reading for each role.
    // Why: `record_gate_container_peaks_with` only writes a sample line and asks for processes
    // when the scope answers a whole memory reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeRunningScope({ path: suiteScope, peakBytes: ... });
    // await writeRunningScope({ path: clippyScope, peakBytes: ... });
    // ```
    write_scope_files(&suite_scope, &case["scopeFiles"]);
    write_scope_files(&clippy_scope, &case["scopeFiles"]);
    // What: `test_pid` is this test process's own process number.
    // Why: Writing it into each fixture `cgroup.procs` lets the production process reader name a
    // real process from the fixture scope, as the TypeScript test did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testPid = process.pid;
    // ```
    let test_pid: u32 = std::process::id();
    // What: `pid_text` is the line format a cgroup process list uses.
    // Why: The production reader splits the file on newlines and parses each line as a process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidText = `${String(testPid)}\n`;
    // ```
    let pid_text: String = format!("{test_pid}\n");
    // What: Each scope's `cgroup.procs` lists this test process.
    // Why: A wrong scope path would make the production reader answer an empty process list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(suiteScope, 'cgroup.procs'), pidText);
    // await writeFile(join(clippyScope, 'cgroup.procs'), pidText);
    // ```
    fs::write(suite_scope.join("cgroup.procs"), pid_text.as_str())
        .expect("suite fixture cgroup.procs writes");
    fs::write(clippy_scope.join("cgroup.procs"), pid_text.as_str())
        .expect("clippy fixture cgroup.procs writes");
    // What: `out_path` is the JSON lines file the recorder writes its samples to.
    // Why: The test reads the recorded process observations from this file after recording ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outPath = join(tree.path, 'peaks.jsonl');
    // ```
    let out_path: PathBuf = tree.path().join("peaks.jsonl");
    // What: `recording` tells the production recorder where its log, output, cgroup root, account
    // and timing bounds are.
    // Why: The fixture uses the same interval and deadline shape as the captured TypeScript test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recording = { logPath, outPath, root, userId, intervalMilliseconds, processIntervalMilliseconds, deadlineMilliseconds };
    // ```
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: out_path.clone(),
        root: Some(root),
        user_id: Some(user_id),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * FIXTURE_DEADLINE_POLLS,
        roles: None,
    };
    // What: `now_ms` is the scripted clock the production recording loop reads.
    // Why: A deterministic clock keeps both roles sampled within one process-read interval.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nowMs = scriptedClock();
    // ```
    let mut now_ms = scripted_clock();
    // What: `calls` records every `(path, count)` the production poll passes to its process reader.
    // Why: This is the observation the missing TypeScript control requires: the reader arguments
    // themselves must match each role's scope and the named process limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls: Array<{ path: string; count: number }> = [];
    // ```
    let mut calls: Vec<(PathBuf, usize)> = Vec::new();
    // What: `read_processes` records its arguments and delegates to the production process reader.
    // Why: The closure must not ignore its path and count; recording them catches a poll that
    // passes the wrong scope or limit, and delegation reads the real fixture `cgroup.procs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readProcesses = async ({ cgroupPath, count }) => { calls.push({ path: cgroupPath, count }); return containerProcesses({ cgroupPath, count }); };
    // ```
    let mut read_processes =
        |path: &Path, count: usize| -> io::Result<Vec<ContainerProcess>> {
            calls.push((path.to_path_buf(), count));
            return container_processes(path, count);
        };
    // What: `gone_scope` is where the first pause moves the Clippy scope.
    // Why: The recorder then marks Clippy's role ended while the suite role keeps sampling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const goneScope = join(tree.path, 'clippy-scope-gone');
    // ```
    let gone_scope: PathBuf = tree.path().join("clippy-scope-gone");
    // What: `poll_index` counts how many pauses the recording loop has made.
    // Why: Moving Clippy's scope only after the first poll has sampled both roles keeps both
    // expected reader calls in the recording.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pollIndex = 0;
    // ```
    let mut poll_index: u64 = 0;
    // What: `pause` is the recorder's scripted wait, which moves Clippy's scope on its first call.
    // Why: The production loop must observe both role scopes before one disappears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pause = () => { if (pollIndex === 0) renameSync(clippyScope, goneScope); pollIndex += 1; };
    // ```
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::rename(clippy_scope.as_path(), gone_scope.as_path()).expect("clippy scope goes");
        }
        poll_index += 1;
    };
    // What: `outcome` is what the production recording loop found for both roles.
    // Why: The path and count assertions only mean something when the recording actually sampled
    // both roles and ended Clippy's scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await recordGateContainerPeaks(recording);
    // ```
    let outcome: GatePeakOutcome = record_gate_container_peaks_with(
        &recording,
        &mut now_ms,
        &mut read_processes,
        &mut pause,
    )
    .expect("both roles record");
    // What: The outcome lists both roles as read and the suite role as still running.
    // Why: This establishes the fixture actually exercised both roles' process reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.rolesRead).toEqual(['suite', 'clippy']);
    // expect(outcome.rolesStillRunning).toEqual(['suite']);
    // ```
    assert_eq!(
        outcome.roles_read,
        vec![GateContainerRole::Suite, GateContainerRole::Clippy]
    );
    assert_eq!(outcome.roles_still_running, vec![GateContainerRole::Suite]);
    // What: `suite_calls` and `clippy_calls` are the process-limit counts recorded for each path.
    // Why: The production poll must pass each role's own scope path and the named process limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suiteCalls = calls.filter((call) => call.path === suiteScope).map((call) => call.count);
    // const clippyCalls = calls.filter((call) => call.path === clippyScope).map((call) => call.count);
    // ```
    let suite_calls: Vec<usize> = calls
        .iter()
        .filter(|(path, _count)| return path == &suite_scope)
        .map(|(_path, count)| return *count)
        .collect();
    let clippy_calls: Vec<usize> = calls
        .iter()
        .filter(|(path, _count)| return path == &clippy_scope)
        .map(|(_path, count)| return *count)
        .collect();
    // What: Both roles have at least one recorded reader call.
    // Why: An empty list would let the per-call assertions pass without production ever passing a
    // role path to its process reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(suiteCalls.length).toBeGreaterThan(0); expect(clippyCalls.length).toBeGreaterThan(0);
    // ```
    assert!(!suite_calls.is_empty(), "the suite scope path is passed to the reader");
    assert!(
        !clippy_calls.is_empty(),
        "the clippy scope path is passed to the reader"
    );
    // What: Every call for each role carries the named process limit.
    // Why: This is the missing control: the injected closure still receives the production count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const count of [...suiteCalls, ...clippyCalls]) expect(count).toBe(namedProcessesPerSample);
    // ```
    for count in suite_calls.iter().chain(clippy_calls.iter()) {
        assert_eq!(*count, NAMED_PROCESSES_PER_SAMPLE);
        assert_eq!(*count, expected_count);
    }
    // What: Every recorded reader call named one of the two role scope paths.
    // Why: A reader call naming any other path would mean production used the wrong scope even if
    // both expected paths also appeared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const call of calls) expect([suiteScope, clippyScope]).toContain(call.path);
    // ```
    for (path, _count) in &calls {
        assert!(
            path == &suite_scope || path == &clippy_scope,
            "unexpected process reader path {}",
            path.display()
        );
    }
    // What: `lines` are the JSON sample lines the production recorder wrote.
    // Why: They show the real fixture process reached the output beside its role's sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = readFileSync(outPath, 'utf8').trim().split('\n').map(JSON.parse);
    // ```
    let lines = parsed_lines(out_path.as_path());
    // What: Every role's sample lines include this test process in `processes`.
    // Why: This confirms the production reader actually read each role's fixture `cgroup.procs`
    // rather than returning an injected record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const role of ['suite', 'clippy']) expect(lines.some((line) => line.role === role && line.processes.some((p) => p.pid === testPid))).toBe(true);
    // ```
    for role in [
        GateContainerRole::Suite,
        GateContainerRole::Clippy,
    ] {
        let found_process: bool = lines.iter().any(|line| {
            let line_role: Option<&str> = line["role"].as_str();
            if line_role != Some(role.as_str()) {
                return false;
            }
            let processes: Option<&Vec<serde_json::Value>> = line["processes"].as_array();
            return processes
                .map(|found| {
                    return found.iter().any(|process| {
                        return process["pid"].as_u64() == Some(u64::from(test_pid));
                    });
                })
                .unwrap_or(false);
        });
        assert!(
            found_process,
            "{} sample names the live fixture process",
            role.as_str()
        );
    }
}
