//! What:
//!  A sidecar control of the production live-pair memory watch's kill-line path over
//!  disposable killed and survived fixture scopes.
//! Why:
//!  The container-run fixture injects a captured kill line and never feeds the production
//!  `GateLivePairMemoryWatch` a killed reading,
//!  so this control proves its `last_read` to
//!  `container_memory_killed_line` wiring for both roles and for a survived reading.

/// Import the production live-pair watch and its trait's kill-line method.
use super::GateLivePairMemoryWatch;
/// Import the child role type the runner asks with.
use crate::gate_child_memory_hook::GateChildMemoryWatch;
/// Import the child role values for both gate containers.
use crate::gate_child_types::GateChildContainerRole;
/// Import the production container scope path builder.
use crate::gate_measurements_cgroup_path::container_cgroup_path_of;
/// Import the production watch constructor and its concrete watch type.
use crate::gate_measurements_memory::{
    ContainerMemoryWatch,
    watch_container_memory,
};
/// Import the JSON value type for the captured fixture scope files.
use serde_json::Value;
/// Import filesystem calls for disposable fixture scope files.
use std::fs;
/// Import path types for the fixture root and scope.
use std::path::{
    Path,
    PathBuf,
};
/// Import the watch poll duration and bounded wait clock.
use std::time::{
    Duration,
    Instant,
};

/// Milliseconds between the test watch's reads of a fixture scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureWatchIntervalMilliseconds = 10;
/// ```
const FIXTURE_WATCH_INTERVAL_MILLISECONDS: u64 = 10;

/// Milliseconds the test waits for the production watch to read a whole fixture sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureWatchDeadlineMilliseconds = 5_000;
/// ```
const FIXTURE_WATCH_DEADLINE_MILLISECONDS: u64 = 5_000;

/// Milliseconds between two looks at the watch's last read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureWatchPollMilliseconds = 5;
/// ```
const FIXTURE_WATCH_POLL_MILLISECONDS: u64 = 5;

/// Make one disposable directory under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/assert-resource-limit-observations-tests', prefix))
/// ```
fn target_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/assert-resource-limit-observations-tests");
    fs::create_dir_all(base.as_path()).expect("observation scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("observation scratch directory is made");
}

/// Read the committed observation cases captured from the TypeScript modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/assert-resource-limit-observations/cases.json', 'utf8'))
/// ```
fn fixture_cases() -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/assert-resource-limit-observations/cases.json");
    let text: String = fs::read_to_string(path).expect("observation fixture cases are readable");
    return serde_json::from_str(text.as_str()).expect("observation fixture cases are valid JSON");
}

/// Write every named scope file under one fixture scope directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(scope, { recursive: true }); for (const [name, text] of Object.entries(files)) writeFile(join(scope, name), text)
/// ```
fn write_scope_files(
    scope: &Path,
    files: &Value,
) {
    fs::create_dir_all(scope).expect("fixture scope directory exists");
    let entries = files.as_object().expect("fixture scope files are an object");
    for (name, text) in entries {
        let content: &str = text.as_str().expect("fixture scope file text is a string");
        fs::write(scope.join(name), content).expect("fixture scope file is written");
    }
}

/// Wait,
/// bounded,
/// until the production watch has kept a whole fixture sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (watch.lastRead() === CGROUP_NOT_THERE) { if (Date.now() > deadline) throw new Error(); await wait(pollMilliseconds); }
/// ```
fn wait_for_sample(watch: &ContainerMemoryWatch) {
    let deadline: Instant =
        Instant::now() + Duration::from_millis(FIXTURE_WATCH_DEADLINE_MILLISECONDS);
    loop {
        if watch.last_read().as_sample().is_some() {
            return;
        }
        if Instant::now() >= deadline {
            panic!("the production memory watch did not read the fixture scope");
        }
        std::thread::sleep(Duration::from_millis(FIXTURE_WATCH_POLL_MILLISECONDS));
    }
}

/// Build the production live-pair watch over one fixture container scope and wait for its sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = watchContainerMemory({ containerId, root, userId, intervalMilliseconds }); await waitForSample(watch);
/// ```
fn started_watch(
    root: &Path,
    container_id: &str,
    user_id: u32,
    scope_files: &Value,
) -> GateLivePairMemoryWatch {
    let scope: PathBuf =
        container_cgroup_path_of(container_id, Some(root), Some(user_id));
    // What: The fixture scope directory is written before the production watch starts reading it.
    // Why: `watch_container_memory` reads its scope as soon as its thread starts, so the files
    // must already hold the killed or survived reading when the watch begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeScopeFiles(scope, fixtureScopeFiles);
    // ```
    write_scope_files(scope.as_path(), scope_files);
    // What: `started` is the production watch reading the disposable fixture scope.
    // Why: The wrapped live-pair watch must read through this real production watch instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = watchContainerMemory({ containerId, root, userId, intervalMilliseconds });
    // ```
    let started: ContainerMemoryWatch = watch_container_memory(
        container_id,
        Some(root),
        Some(user_id),
        Duration::from_millis(FIXTURE_WATCH_INTERVAL_MILLISECONDS),
    );
    // What: The wait lets the production watch keep the fixture scope's whole reading.
    // Why: `killed_line` reads `last_read`, which starts as the not-there reading until the
    // watch thread's first read completes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForSample(started);
    // ```
    wait_for_sample(&started);
    // What: The wrapped live-pair watch is the production adapter under test.
    // Why: Constructing it with the real production watch exercises its `last_read` to kill-line
    // conversion rather than a captured fixture string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairWatch = { watch: started };
    // ```
    return GateLivePairMemoryWatch {
        watch: started,
    };
}

#[test]
fn gate_live_pair_memory_watch_reports_a_killed_line_and_none_for_a_survived_reading() {
    // What: `fixture` holds the captured TypeScript scope files and expected kill lines.
    // Why: The killed and survived readings and their lines come from the committed capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('cases.json', 'utf8')).memoryKilledLine;
    // ```
    let fixture = fixture_cases();
    // What: `section` is the memory kill line section of the captured fixture.
    // Why: It names both fixture container IDs, the account and the expected lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const section = fixture.memoryKilledLine;
    // ```
    let section = &fixture["memoryKilledLine"];
    // What: `user_id` is the fixture account whose cgroup layout the watch resolves.
    // Why: The production watch's scope path must land on the disposable fixture directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const userId = section.userId;
    // ```
    let user_id: u32 = u32::try_from(section["userId"].as_u64().expect("user ID is a number"))
        .expect("fixture user ID fits u32");
    // What: `killed_id` and `survived_id` name the two disposable fixture scopes.
    // Why: Each watch reads a distinct scope directory holding its own captured cgroup files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const killedId = section.killedContainerId; const survivedId = section.survivedContainerId;
    // ```
    let killed_id: &str = section["killedContainerId"]
        .as_str()
        .expect("killed container ID is a string");
    let survived_id: &str = section["survivedContainerId"]
        .as_str()
        .expect("survived container ID is a string");
    // What: `tree` is the disposable cgroup hierarchy root for both fixture scopes.
    // Why: No host control group is read or changed by this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = await mkdtemp(join(destination, 'live-pair-memory-'));
    // ```
    let tree = target_scratch("live-pair-memory-");
    // What: `killed_pair` is the production live-pair watch over the killed fixture scope.
    // Why: It must turn the production watch's killed last reading into the captured sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const killedPair = startedWatch({ root: tree.path, containerId: killedId, userId, files: section.killedScopeFiles });
    // ```
    let killed_pair = started_watch(
        tree.path(),
        killed_id,
        user_id,
        &section["killedScopeFiles"],
    );
    // What: `suite_killed` and `clippy_killed` are the lines for both child roles.
    // Why: The child role mapping must choose the matching container name for a killed reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suiteKilled = containerMemoryKilledLine({ role: 'suite', sample: killedPair.watch.lastRead() });
    // const clippyKilled = containerMemoryKilledLine({ role: 'clippy', sample: killedPair.watch.lastRead() });
    // ```
    let suite_killed: Option<String> = killed_pair.killed_line(GateChildContainerRole::Suite);
    let clippy_killed: Option<String> = killed_pair.killed_line(GateChildContainerRole::Clippy);
    // What: Stopping the watch ends its reading thread before assertions inspect the lines.
    // Why: A failed stop is itself an error the production watch must not swallow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await killedPair.watch.stop();
    // ```
    killed_pair.stop().expect("killed watch stops");
    // What: `expected_suite_killed` and `expected_clippy_killed` are the captured sentences.
    // Why: The production line must match the TypeScript formatter's sentence for each role.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedSuiteKilled = section.expectedKilledForSuite;
    // const expectedClippyKilled = section.expectedKilledForClippy;
    // ```
    let expected_suite_killed: &str = section["expectedKilledForSuite"]
        .as_str()
        .expect("expected suite kill line is a string");
    let expected_clippy_killed: &str = section["expectedKilledForClippy"]
        .as_str()
        .expect("expected clippy kill line is a string");
    // What: Both killed lines name their container and the memory kill.
    // Why: This is the control the review note requires for a killed sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(suiteKilled).toContain('was killed for memory'); expect(clippyKilled).toContain('was killed for memory');
    // ```
    assert!(
        suite_killed
            .as_deref()
            .map(|line| return line.contains("was killed for memory"))
            .unwrap_or(false),
        "suite killed line carries the memory kill wording"
    );
    assert!(
        clippy_killed
            .as_deref()
            .map(|line| return line.contains("was killed for memory"))
            .unwrap_or(false),
        "clippy killed line carries the memory kill wording"
    );
    // What: Each killed line equals the captured TypeScript sentence.
    // Why: The wording, bound, peak and raising options must stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(suiteKilled).toBe(expectedSuiteKilled); expect(clippyKilled).toBe(expectedClippyKilled);
    // ```
    assert_eq!(suite_killed.as_deref(), Some(expected_suite_killed));
    assert_eq!(clippy_killed.as_deref(), Some(expected_clippy_killed));
    // What: `survived_pair` is the production live-pair watch over the survived fixture scope.
    // Why: A container that met no kill must print no memory line for either role.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const survivedPair = startedWatch({ root: tree.path, containerId: survivedId, userId, files: section.survivedScopeFiles });
    // ```
    let survived_pair = started_watch(
        tree.path(),
        survived_id,
        user_id,
        &section["survivedScopeFiles"],
    );
    // What: `suite_survived` and `clippy_survived` must both be absent.
    // Why: A survived reading has `oom_kill` zero, so neither role yields a kill sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suiteSurvived = containerMemoryKilledLine({ role: 'suite', sample: survivedPair.watch.lastRead() });
    // const clippySurvived = containerMemoryKilledLine({ role: 'clippy', sample: survivedPair.watch.lastRead() });
    // ```
    let suite_survived: Option<String> = survived_pair.killed_line(GateChildContainerRole::Suite);
    let clippy_survived: Option<String> =
        survived_pair.killed_line(GateChildContainerRole::Clippy);
    // What: Stopping the second watch ends its reading thread before assertions run.
    // Why: The control leaves no watch thread alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await survivedPair.watch.stop();
    // ```
    survived_pair.stop().expect("survived watch stops");
    // What: The captured fixture records no line for a survived reading.
    // Why: The assertion below checks production against the same captured observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(section.expectedSurvivedForSuite).toBeNull();
    // ```
    assert!(section["expectedSurvivedForSuite"].is_null());
    // What: Both survived roles return no line.
    // Why: This is the negative half of the review note's control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(suiteSurvived).toBeNull(); expect(clippySurvived).toBeNull();
    // ```
    assert_eq!(suite_survived, None);
    assert_eq!(clippy_survived, None);
}
