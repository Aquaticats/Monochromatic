//! What:
//!  Runs one captured held image resolution case through `fuzz_base_image_with`,
//!  observes the stand-in child during the held call and asserts cleanup after it.
//! Why:
//!  The captured fixture fixes the output and calls,
//!  while these controls add the elapsed deadline bound and the whole-tree cleanup the TypeScript test asserted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const base = await fuzzBaseImage({ imageName, environment });
//! // await waitsForNoProcessNaming({ text: standIn.directory });
//! ```

use crate::assert_image_resolution_timeouts_support::case_fixture::{
    RESOLVER_REASON,
    case_named,
    fixture_calls,
    image_is_one_of_the_resolvers,
    normalize_text,
    normalize_value,
};
use crate::assert_image_resolution_timeouts_support::process_table::{
    CLEANUP_PATIENCE,
    assert_no_process_naming,
    wait_for_process_naming,
};
use crate::assert_image_resolution_timeouts_support::standin::StandinFixture;
use git_policy_cli_container_tests::base_image_command_error::BaseImageCommandError;
use git_policy_cli_container_tests::base_image_command_fuzz::{
    BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
    BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
    FuzzBaseImage,
    FuzzBaseImageDeadlines,
    FuzzBaseImageInput,
    fuzz_base_image_with,
};
use git_policy_cli_container_tests::base_image_command_resolver::{
    BaseImageKind,
    BaseImageResolution,
};
use git_policy_cli_container_tests::container_image_base_image_constants::CACHYOS_IMAGE_V4;
use serde_json::Value;
use std::time::Duration;
use std::time::Instant;

/// Shortened deadline the Rust controls give held pull and inspect calls.
pub const HELD_DEADLINE_MILLISECONDS: u64 = 2_000;

/// Shortened deadline as a duration for the held calls.
pub const HELD_DEADLINE: Duration = Duration::from_millis(HELD_DEADLINE_MILLISECONDS);

/// One held case's observations from the Rust resolver.
pub struct HeldCaseRun {
    /// Fixture case this run replays.
    pub case: Value,
    /// Resolver answer,
    /// either the base image or its refusal.
    pub result: Result<FuzzBaseImage, BaseImageCommandError>,
    /// Standard output bytes as text.
    pub stdout: String,
    /// Standard error bytes as text.
    pub stderr: String,
    /// Calls the stand-in recorded with their original image reference.
    pub raw_calls: Vec<Vec<String>>,
    /// Result normalized to the fixture placeholders.
    pub normalized_result: Value,
    /// Standard output normalized to the fixture placeholders.
    pub normalized_stdout: String,
    /// Standard error normalized to the fixture placeholders.
    pub normalized_stderr: String,
    /// Calls normalized to the fixture placeholders.
    pub normalized_calls: Vec<Vec<String>>,
    /// Time the resolver call took,
    /// including its deadline stop.
    pub elapsed: Duration,
    /// Whether the stand-in's child process was seen while the call was held.
    pub child_seen: bool,
}

/// Builds the deadlines that shorten the call while keeping the captured printed bounds.
fn held_deadlines() -> FuzzBaseImageDeadlines {
    // What: `deadlines` pairs each shortened clock with the production printed millisecond.
    // Why:  The warning and refusal sentences must keep the captured 120000 ms and 60000 ms bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // { pull: heldDeadline, inspect: heldDeadline, pullMilliseconds: 120000, inspectMilliseconds: 60000 }
    // ```
    return FuzzBaseImageDeadlines {
        pull: HELD_DEADLINE,
        inspect: HELD_DEADLINE,
        pull_milliseconds: BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
        inspect_milliseconds: BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
    };
}

/// Wraps an observed value the way the fixture records a successful result.
fn ok_value(value: Value) -> Value {
    // What: `object` holds the ok flag and the returned base image.
    // Why:  The fixture result shape mirrors the TypeScript probe's JSON record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // { ok: true, value }
    // ```
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    object.insert(String::from("ok"), Value::Bool(true));
    object.insert(String::from("value"), value);
    return Value::Object(object);
}

/// Wraps an error the way the fixture records a refusal.
fn error_value(error: &BaseImageCommandError) -> Value {
    // What: `detail` holds the error class name and message.
    // Why:  Both branches of the resolver result compare in one JSON shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // { ok: false, error: { name: error.name, message: error.message } }
    // ```
    let mut detail: serde_json::Map<String, Value> = serde_json::Map::new();
    detail.insert(String::from("name"), Value::String(error.name().to_owned()));
    detail.insert(
        String::from("message"),
        Value::String(error.message().to_owned()),
    );
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    object.insert(String::from("ok"), Value::Bool(false));
    object.insert(String::from("error"), Value::Object(detail));
    return Value::Object(object);
}

/// Runs one named held fixture case and waits for its stand-in processes to end.
pub fn run_held_case(name: &str) -> HeldCaseRun {
    // What: `case` is the recorded input and expectation chosen by name.
    // Why:  Each Rust control replays one captured TypeScript assertion's inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const caseRecord = cases.find((entry) => entry.name === name);
    // ```
    let case: Value = case_named(name);
    // What: `standin` owns this run's unique directory, answers and call log.
    // Why:  The process table look names only processes of this fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const standin = await createStandIn(caseRecord.config);
    // ```
    let standin: StandinFixture = StandinFixture::new(&case["config"]);
    // What: `environment` closes PATH, HOME and XDG_RUNTIME_DIR to this fixture.
    // Why:  No host Podman or user state is reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const environment = standin.environment;
    // ```
    let environment: std::collections::BTreeMap<String, String> = standin.environment();
    // What: `directory` is the unique text the stand-in's child carries in its arguments.
    // Why:  Every process table look targets only this run's fixture directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const directory = standin.directory;
    // ```
    let directory: String = standin.directory_text();
    // What: `image_name` is the sidecar name the recorded resolver call uses.
    // Why:  The resolver's refusal and fixture branch on this name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const imageName = caseRecord.args[0].imageName;
    // ```
    let image_name: &str = case["args"][0]["imageName"]
        .as_str()
        .expect("image name is a string");
    // What: `deadlines` shortens the clock while keeping the captured printed bounds.
    // Why:  The held cases finish in the test's own time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const deadlines = { pull: 100, inspect: 100 };
    // ```
    let deadlines: FuzzBaseImageDeadlines = held_deadlines();
    // What: `(result, stdout, stderr, elapsed, child_seen)` are the thread's answer and observer's finding.
    // Why:  The observer checks the child exists before the deadline joins the resolver thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const started = performance.now();
    // // const result = await fuzzBaseImage({ imageName, environment });
    // // const elapsed = performance.now() - started;
    // // const childSeen = processesNaming({ text: directory }).length > 0;
    // ```
    let (result, stdout_bytes, stderr_bytes, elapsed, child_seen) = std::thread::scope(|scope| {
        // What: `handle` is the scoped thread running the synchronous Rust resolver.
        // Why:  The body blocks on the deadline, so the observer runs beside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const promise = fuzzBaseImage({ imageName, environment });
        // ```
        let handle = scope.spawn(|| {
            // What: `input` names the sidecar and its closed child environment.
            // Why:  `fuzz_base_image_with` takes both as one record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // const input = { imageName, environment };
            // ```
            let input: FuzzBaseImageInput<'_> = FuzzBaseImageInput {
                image_name,
                environment: Some(&environment),
            };
            // What: `resolver` returns the fixed v4 CachyOS image the fixture's placeholders stand for.
            // Why:  The captured behavior does not depend on this host's CPU level.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // const resolve = () => ({ image: CACHYOS_IMAGE_V4, kind: 'cachyos-v4', reason: '...' });
            // ```
            let mut resolver = |_requested_name: &str| {
                // What: returns one allowed v4 CachyOS resolution.
                // Why:  The captured warning and refusal name a normalized CachyOS image.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // return { image: CACHYOS_IMAGE_V4, kind: 'cachyos-v4', reason: RESOLVER_REASON };
                // ```
                return Ok(BaseImageResolution {
                    image: String::from(CACHYOS_IMAGE_V4),
                    kind: BaseImageKind::CachyosV4,
                    reason: String::from(RESOLVER_REASON),
                });
            };
            // What: `captured_stdout` and `captured_stderr` collect the resolver's printed lines.
            // Why:  Tests compare them against the captured output without touching process streams.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // const stdout = new MemoryWritable(); const stderr = new MemoryWritable();
            // ```
            let mut captured_stdout: Vec<u8> = Vec::new();
            let mut captured_stderr: Vec<u8> = Vec::new();
            // What: `started` marks the call's start for the elapsed bound.
            // Why:  The control checks the call reached its deadline and did not run far past it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // const askedAt = performance.now();
            // ```
            let started: Instant = Instant::now();
            let outcome: Result<FuzzBaseImage, BaseImageCommandError> = fuzz_base_image_with(
                &input,
                &deadlines,
                &mut resolver,
                &mut captured_stdout,
                &mut captured_stderr,
            );
            let call_elapsed: Duration = started.elapsed();
            return (outcome, captured_stdout, captured_stderr, call_elapsed);
        });
        // What: `child_seen` records whether the stand-in's child appeared during the hold.
        // Why:  Without this look, a fixture that never spawned a child would make cleanup vacuous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const childSeen = await waitForProcessNaming({ text: directory, bound: heldDeadline });
        // ```
        let child_seen: bool = wait_for_process_naming(directory.as_str(), HELD_DEADLINE);
        // What: `outcome` joins the resolver thread and takes its answer.
        // Why:  The resolver returns only after its deadline stopped the held stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const result = await promise;
        // ```
        let outcome = handle.join().expect("held resolver thread finishes");
        return (outcome.0, outcome.1, outcome.2, outcome.3, child_seen);
    });
    // What: waits until no process names this fixture directory.
    // Why:  This is the whole-tree cleanup the captured TypeScript test asserts after the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // await waitsForNoProcessNaming({ text: directory });
    // ```
    assert_no_process_naming(directory.as_str(), CLEANUP_PATIENCE);
    // What: `stdout` and `stderr` render the captured bytes as text.
    // Why:  The fixture comparisons are text comparisons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const stdout = Buffer.from(stdoutBytes).toString('utf8');
    // ```
    let stdout: String = String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
    // What: `raw_calls` reads the recorded arguments before normalization.
    // Why:  The controls check the actual image reference and pull argument too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const calls = await recordedCalls({ directory: standin.directory });
    // ```
    let raw_calls: Vec<Vec<String>> = standin.read_raw_calls();
    // What: `normalized_result` turns the result into the fixture's JSON shape.
    // Why:  The captured result records either a base image or a named error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const actualResult = result.ok ? { ok: true, value: result.value } : { ok: false, error: { name, message } };
    // ```
    let actual_result: Value = match &result {
        Ok(base) => {
            // What: serializes the returned base image record.
            // Why:  The fixture compares image, id and buildArguments as one object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // JSON.parse(JSON.stringify(base))
            // ```
            let value: Value = serde_json::to_value(base).expect("FuzzBaseImage serializes");
            ok_value(value)
        }
        Err(error) => error_value(error),
    };
    let normalized_result: Value = normalize_value(&actual_result, standin.root.path());
    // What: normalizes the printed streams and calls against the fixture root.
    // Why:  The fixture carries placeholders for the host-resolved image and fixture path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // normalizeText(stdout, roots); normalizeCall(call, roots);
    // ```
    let normalized_stdout: String = normalize_text(stdout.as_str(), standin.root.path());
    let normalized_stderr: String = normalize_text(stderr.as_str(), standin.root.path());
    let normalized_calls: Vec<Vec<String>> = raw_calls
        .iter()
        .map(|call| {
            return call
                .iter()
                .map(|argument| {
                    return normalize_text(argument.as_str(), standin.root.path());
                })
                .collect();
        })
        .collect();
    return HeldCaseRun {
        case,
        result,
        stdout,
        stderr,
        raw_calls,
        normalized_result,
        normalized_stdout,
        normalized_stderr,
        normalized_calls,
        elapsed,
        child_seen,
    };
}

/// Asserts one replayed case matches its captured result,
/// streams and calls.
fn assert_replay_matches_fixture(run: &HeldCaseRun) {
    // What: `name` names the fixture case in assertion messages.
    // Why:  A wrong output names which captured case disagreed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const name = caseRecord.name;
    // ```
    let name: &str = run.case["name"]
        .as_str()
        .expect("fixture case name is text");
    assert_eq!(run.normalized_result, run.case["result"], "{name} result");
    assert_eq!(
        run.normalized_stdout,
        run.case["stdout"].as_str().expect("fixture stdout is text"),
        "{name} stdout"
    );
    assert_eq!(
        run.normalized_stderr,
        run.case["stderr"].as_str().expect("fixture stderr is text"),
        "{name} stderr"
    );
    assert_eq!(
        run.normalized_calls,
        fixture_calls(&run.case["calls"]),
        "{name} calls"
    );
}

/// Returns the image reference a recorded pull asked for,
/// or empty text when none was recorded.
fn pulled_image_of(calls: &[Vec<String>]) -> &str {
    // What: scans recorded calls for a pull verb.
    // Why:  The refusal sentences must name the image the pull was asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const pull = calls.find((args) => args[0] === 'pull');
    // // return pull?.[3] ?? '';
    // ```
    for call in calls {
        if call.first().map(String::as_str) == Some("pull") {
            return call.get(3).map(String::as_str).unwrap_or("");
        }
    }
    return "";
}

/// Replays the captured held pull with a child process and a host copy.
pub fn held_pull_with_child_continues_from_host_copy() {
    // What: `run` replays the held pull whose inspect finds a local copy.
    // Why:  The campaign continues from that copy with a warning naming the image and deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const run = replayCase('fuzz-base-image-held-pull-child-continues-with-copy');
    // ```
    let run: HeldCaseRun = run_held_case("fuzz-base-image-held-pull-child-continues-with-copy");
    assert_replay_matches_fixture(&run);
    // What: `base` is the returned base image record.
    // Why:  The pull deadline must not refuse when the host holds a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const base = result.value;
    // ```
    let base: &FuzzBaseImage = match &run.result {
        Ok(base) => base,
        Err(error) => panic!(
            "resolver refused where the host holds a copy: {}: {}",
            error.name(),
            error.message()
        ),
    };
    // What: `expected_id` is the captured local image ID.
    // Why:  The answer keeps the digits the recorded inspect printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const expectedId = caseRecord.result.value.id;
    // ```
    let expected_id: &str = run.case["result"]["value"]["id"]
        .as_str()
        .expect("fixture id is text");
    assert_eq!(base.id, expected_id, "host copy id");
    assert!(
        image_is_one_of_the_resolvers(base.image.as_str()),
        "resolved image is one of the CachyOS latest references: {}",
        base.image
    );
    assert_eq!(
        base.build_arguments,
        vec![
            String::from("--build-arg"),
            format!("CACHYOS_IMAGE={}", base.image),
        ],
        "build arguments"
    );
    // What: `pulled_image` is the image reference recorded in the pull call.
    // Why:  The copy came from reading the ID of the image the pull asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const pulledImage = pulledImageOf({ calls });
    // ```
    let pulled_image: &str = pulled_image_of(run.raw_calls.as_slice());
    assert_eq!(pulled_image, base.image.as_str(), "pulled image");
    // What: `expected_line` is the base image line naming the actual image and host copy ID.
    // Why:  The resolver continues from the host copy it read and reports it on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const line = `Base image ${base.image} (${base.id}):`;
    // // expect(stdout).toContain(line);
    // ```
    let expected_line: String = format!("Base image {} ({})", base.image, base.id);
    assert!(
        run.stdout.contains(expected_line.as_str()),
        "standard output names the base image and host copy ID: {}",
        run.stdout
    );
    // What: `expected_warning` is the deadline warning naming the actual image and ID.
    // Why:  The copy came from the host and may not be the registry's latest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const warning = `Pulling ${base.image} was ended at its ${pullMs} ms deadline, so the campaign continues from the copy the host holds (${base.id})`;
    // ```
    let expected_warning: String = format!(
        "Pulling {} was ended at its {} ms deadline, so the campaign continues from the copy the host holds ({})",
        base.image, BASE_IMAGE_PULL_DEADLINE_MILLISECONDS, base.id
    );
    assert!(
        run.stderr.contains(expected_warning.as_str()),
        "warning names the image, deadline and host copy: {}",
        run.stderr
    );
    assert!(
        run.child_seen,
        "the stand-in started its child process while the pull was held"
    );
    // What: `upper_bound` is the captured assertion's twice-the-pull-deadline bound.
    // Why:  The resolver waited for its deadline but did not hang past it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const upper = pullDeadline * 2;
    // ```
    let upper_bound: Duration = HELD_DEADLINE.saturating_mul(2);
    assert!(
        run.elapsed >= HELD_DEADLINE,
        "elapsed {:?} reached the {} ms pull deadline",
        run.elapsed,
        HELD_DEADLINE_MILLISECONDS
    );
    assert!(
        run.elapsed < upper_bound,
        "elapsed {:?} stayed below twice the pull deadline ({:?})",
        run.elapsed,
        upper_bound
    );
}

/// Replays the captured held pull with a child process and no host copy.
pub fn held_pull_with_child_without_host_copy_refuses() {
    // What: `run` replays the held pull whose inspect finds no local copy.
    // Why:  The campaign must refuse and name the image and pull deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const run = replayCase('fuzz-base-image-held-pull-child-refuses-without-copy');
    // ```
    let run: HeldCaseRun = run_held_case("fuzz-base-image-held-pull-child-refuses-without-copy");
    assert_replay_matches_fixture(&run);
    // What: `error` is the resolver's refusal.
    // Why:  No host copy means the campaign cannot continue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const caught = result.error;
    // ```
    let error: &BaseImageCommandError = match &run.result {
        Err(error) => error,
        Ok(base) => panic!(
            "resolver returned base image {} where no copy exists",
            base.id
        ),
    };
    assert_eq!(error.name(), "NativeVerificationError", "refusal class");
    // What: `image` is the image reference the recorded pull asked for.
    // Why:  The refusal must name the image that was pulled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const image = pulledImageOf({ calls });
    // ```
    let image: &str = pulled_image_of(run.raw_calls.as_slice());
    assert!(
        image_is_one_of_the_resolvers(image),
        "refusal names one of the resolver images: {image}"
    );
    // What: `expected` names the image and the captured pull deadline.
    // Why:  The refusal distinguishes a deadline ending from a registry failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const expected = `Pulling ${image} was ended at its ${pullMs} ms deadline, and the host holds no copy to continue from.`;
    // ```
    let expected: String = format!(
        "Pulling {image} was ended at its {} ms deadline, and the host holds no copy to continue from.",
        BASE_IMAGE_PULL_DEADLINE_MILLISECONDS
    );
    assert!(
        error.message().contains(expected.as_str()),
        "refusal names the image, deadline and missing copy: {}",
        error.message()
    );
    assert!(
        run.child_seen,
        "the stand-in started its child process while the pull was held"
    );
}

/// Replays the captured held inspect with a child process.
pub fn held_inspect_with_child_refuses() {
    // What: `run` replays the successful pull followed by a held inspect.
    // Why:  A read ended at its deadline leaves no ID to record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const run = replayCase('fuzz-base-image-held-inspect-child-refuses');
    // ```
    let run: HeldCaseRun = run_held_case("fuzz-base-image-held-inspect-child-refuses");
    assert_replay_matches_fixture(&run);
    // What: `error` is the inspection deadline refusal.
    // Why:  The campaign holds no ID and must stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const caught = result.error;
    // ```
    let error: &BaseImageCommandError = match &run.result {
        Err(error) => error,
        Ok(base) => panic!(
            "resolver returned base image {} where the ID read ended",
            base.id
        ),
    };
    assert_eq!(error.name(), "NativeVerificationError", "refusal class");
    // What: `image` is the image reference the recorded pull asked for.
    // Why:  The refusal must name the image whose ID read ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const image = pulledImageOf({ calls });
    // ```
    let image: &str = pulled_image_of(run.raw_calls.as_slice());
    assert!(
        image_is_one_of_the_resolvers(image),
        "refusal names one of the resolver images: {image}"
    );
    // What: `expected` names the image and the captured inspect deadline.
    // Why:  The refusal names the inspect bound and the missing ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const expected = `Reading the ID of ${image} was ended at its ${inspectMs} ms deadline`;
    // ```
    let expected: String = format!(
        "Reading the ID of {image} was ended at its {} ms deadline",
        BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS
    );
    assert!(
        error.message().contains(expected.as_str()),
        "refusal names the image and inspect deadline: {}",
        error.message()
    );
    assert!(
        run.child_seen,
        "the stand-in started its child process while the inspect was held"
    );
}
