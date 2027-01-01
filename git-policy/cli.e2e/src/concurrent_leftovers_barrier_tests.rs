//! What:
//!  Captured-fixture controls for barrier marker wrappers.
//! Why:
//!  The hold and release files,
//!  marker path,
//!  timeout and outcome mapping must match the TypeScript fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // barrier-fixture.ts holdAt, releaseAt, reached and settleWithin cases
//! ```

use crate::commit_helper_marker_barrier::{
    hold_path,
    marker_path,
    release_path,
};
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    MarkerWait,
    MarkerWaitFuture,
    MarkerWaitRequest,
    MarkerWaiter,
    NEVER_MARKER,
    hold_at,
    reached,
    release_at,
    settle_within,
};
use crate::concurrent_leftovers_fixture::{
    barrier_fixture,
    error_mentions_code,
    scratch_directory,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// What:
///  A marker waiter that checks one request and returns a configured outcome.
/// Why:
///  The barrier wrappers own path and timeout construction while the sibling process fixture owns the actual polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { expectedPath, expectedTimeout, expectedSettled, output }
/// ```
struct RecordingWaiter {
    /// Path the wrapper must request.
    expected_path: PathBuf,
    /// Timeout in milliseconds the wrapper must request.
    expected_timeout: u64,
    /// Whether the marker file must exist when the waiter runs.
    expected_marker_present: bool,
    /// Whether the settlement callback must return true.
    expected_settled: bool,
    /// Outcome the waiter returns.
    output: MarkerWait,
}

/// Methods implementing the supplied marker waiter boundary.
impl MarkerWaiter for RecordingWaiter {
    /// What:
    ///  Check the request fields and return the configured outcome.
    /// Why:
    ///  This pins the wrapper's arguments and result mapping without duplicating polling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async waitForMarker(request) { ...; return this.output; }
    /// ```
    fn wait_for_marker<'a>(
        &'a mut self,
        request: MarkerWaitRequest<'a>,
    ) -> MarkerWaitFuture<'a> {
        // What: Build a future that checks the request and returns the captured result.
        // Why: The trait method returns a boxed future for the caller to await.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (async () => { ... })();
        // ```
        return Box::pin(async move {
            // What: Compare the requested marker path.
            // Why: Reached uses the event marker and settleWithin uses the never marker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(request.path).toEqual(this.expectedPath);
            // ```
            assert_eq!(request.path, self.expected_path);
            // What: Compare the requested timeout.
            // Why: Reached uses the barrier bound and settleWithin uses its window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(request.timeoutMs).toBe(this.expectedTimeout);
            // ```
            assert_eq!(request.timeout_milliseconds, self.expected_timeout);
            // What: Compare whether the marker file exists.
            // Why: The fixture records whether the marker case had a marker file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(existsSync(request.path)).toBe(this.expectedMarkerPresent);
            // ```
            let marker_present: bool = request.path.exists();
            assert_eq!(marker_present, self.expected_marker_present);
            // What: Invoke the supplied settlement callback.
            // Why: The wrapper must forward the caller's process state check.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(request.isSettled()).toBe(this.expectedSettled);
            // ```
            let mut settled_check = request.is_settled;
            let settled: bool = settled_check();
            assert_eq!(settled, self.expected_settled);
            // What: Return the configured outcome.
            // Why: The wrapper's mapping is compared with the captured word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.output;
            // ```
            return Ok(self.output);
        });
    }
}

/// What:
///  A waiter that always rejects with one error.
/// Why:
///  Both wrappers must propagate a process waiter failure as a boundary error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async waitForMarker() { throw new Error('waiter failed'); }
/// ```
struct FailingWaiter;

/// Methods returning one rejection from the supplied waiter boundary.
impl MarkerWaiter for FailingWaiter {
    /// What:
    ///  Return a rejected future.
    /// Why:
    ///  Checks the wrapper's error propagation branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async waitForMarker() { throw new Error('waiter failed'); }
    /// ```
    fn wait_for_marker<'a>(
        &'a mut self,
        _request: MarkerWaitRequest<'a>,
    ) -> MarkerWaitFuture<'a> {
        // What: Return a future producing the configured error.
        // Why: The wrapper must propagate it rather than mapping to a false result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.reject(new Error('waiter failed'));
        // ```
        return Box::pin(async {
            return Err("waiter failed".to_owned());
        });
    }
}

/// What:
///  Decode one captured outcome word into the enum.
/// Why:
///  Fixture outputs store the TypeScript union strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output as 'marker' | 'settled' | 'timeout'
/// ```
fn marker_wait_from_word(word: &str) -> MarkerWait {
    // What: Match the captured word to its outcome variant.
    // Why: An unexpected word is a fixture defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return word;
    // ```
    return match word {
        "marker" => MarkerWait::Marker,
        "settled" => MarkerWait::Settled,
        "timeout" => MarkerWait::Timeout,
        other => panic!("unexpected marker wait word: {other}"),
    };
}

/// What:
///  Compare the captured barrier constant and fixture metadata.
/// Why:
///  The barrier wrappers must keep the recorded timeout value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(BARRIER_TIMEOUT_MS).toBe(60_000);
/// ```
#[test]
fn barrier_constant_and_fixture_metadata_match_capture() {
    let fixture = barrier_fixture();
    // What: Compare the timeout constant with the captured number.
    // Why: Production wrappers and the TypeScript fixture share one bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(BARRIER_TIMEOUT_MS).toBe(fixture.barrierTimeoutMilliseconds);
    // ```
    assert_eq!(
        fixture.barrier_timeout_milliseconds,
        BARRIER_TIMEOUT_MILLISECONDS
    );
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(
        fixture.source.revision,
        "05ebeceef77c305fc473a743cab99ed153af6618"
    );
    assert_eq!(
        fixture.normalization.normalized_fields,
        vec!["holdAndRelease.files".to_owned()]
    );
    assert_eq!(NEVER_MARKER, "/nonexistent/e2e-settle-window");
}

/// What:
///  Compare hold and release file creation with the captured file names and contents.
/// Why:
///  The hook and editor helpers look for these exact marker file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdAt({ repository, token, event });
/// await releaseAt({ repository, token, event });
/// ```
#[tokio::test]
async fn hold_and_release_files_match_capture() {
    let fixture = barrier_fixture();
    // What: Create a disposable marker directory.
    // Why: The helpers write marker files there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("concurrent-leftovers-barrier-hold-");
    let markers: PathBuf = root.path().join("markers");
    fs::create_dir_all(markers.as_path()).expect("the marker directory is created");
    // What: Write the hold and release files for one token and event.
    // Why: These are the two files the capture lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await holdAt({ repository: { markerDir: markers }, token: 'tok', event: 'pre-commit' });
    // await releaseAt({ repository: { markerDir: markers }, token: 'tok', event: 'pre-commit' });
    // ```
    hold_at(markers.as_path(), "tok", "pre-commit")
        .await
        .expect("the hold file is written");
    release_at(markers.as_path(), "tok", "pre-commit")
        .await
        .expect("the release file is written");
    // What: Check the shared helper paths equal the written locations.
    // Why: Both sides must agree on `<token>.<event>.hold` and `.release`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(exit).to...
    // ```
    assert!(hold_path(markers.as_path(), "tok", "pre-commit").exists());
    assert!(release_path(markers.as_path(), "tok", "pre-commit").exists());
    // What: Collect the directory's file names and contents.
    // Why: The fixture stores both exact names and empty contents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = Object.fromEntries(names.sort().map((name) => [name, readFile(...)]));
    // ```
    let mut actual: BTreeMap<String, String> = BTreeMap::new();
    for listed in fs::read_dir(markers.as_path()).expect("the marker directory is readable") {
        // What: Read one marker entry name.
        // Why: The fixture maps names to contents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let entry = listed.expect("the marker entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: Read the file's exact contents.
        // Why: Empty contents are part of the captured file map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = await readFile(join(markers, name), 'utf8');
        // ```
        let content: String =
            fs::read_to_string(entry.path()).expect("the marker file is readable");
        actual.insert(name, content);
    }
    assert_eq!(actual, fixture.hold_and_release.files);
}

/// What:
///  Compare every captured `reached` case with the wrapper's supplied request.
/// Why:
///  The marker path,
///  barrier timeout and outcome word must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await reached({ repository, token, running, event })).toBe(output);
/// ```
#[tokio::test]
async fn reached_cases_match_capture() {
    let fixture = barrier_fixture();
    // What: Create a disposable root for reached marker folders.
    // Why: Each case uses its own marker directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("concurrent-leftovers-barrier-reached-");
    for (index, test_case) in fixture.reached.iter().enumerate() {
        // What: Create this case's marker directory.
        // Why: The case may place a marker file before the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const markers = join(root, `case-${index}`);
        // ```
        let markers: PathBuf = root.path().join(format!("case-{index}"));
        fs::create_dir_all(markers.as_path()).expect("the reached marker directory is created");
        if test_case.marker_present {
            // What: Create the event marker the case expects.
            // Why: The waiter checks whether the requested marker path exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await writeFile(join(markers, 'tok.pre-commit'), '');
            // ```
            fs::write(
                marker_path(markers.as_path(), "tok", "pre-commit").as_path(),
                "",
            )
            .expect("the reached marker file is written");
        }
        // What: Build the waiter that checks the wrapper request.
        // Why: Its configured output is the captured outcome word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiter = { expectedPath: join(markers, 'tok.pre-commit'), ... };
        // ```
        let mut waiter = RecordingWaiter {
            expected_path: marker_path(markers.as_path(), "tok", "pre-commit"),
            expected_timeout: BARRIER_TIMEOUT_MILLISECONDS,
            expected_marker_present: test_case.marker_present,
            expected_settled: test_case.is_settled,
            output: marker_wait_from_word(test_case.output.as_str()),
        };
        // What: Call reached with the case's settlement answer.
        // Why: The wrapper must forward it and return the waiter's outcome.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = await reached({ repository: { markerDir: markers }, token: 'tok', event: 'pre-commit', running });
        // ```
        let outcome: MarkerWait = reached(
            markers.as_path(),
            "tok",
            "pre-commit",
            || {
                return test_case.is_settled;
            },
            &mut waiter,
        )
        .await
        .expect("the reached wrapper succeeds");
        assert_eq!(
            outcome.as_str(),
            test_case.output.as_str(),
            "{}",
            test_case.name
        );
    }
}

/// What:
///  Compare every captured `settleWithin` case with the wrapper's supplied request.
/// Why:
///  The never-marker path,
///  window length and boolean mapping must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await settleWithin({ running, windowMs })).toBe(output);
/// ```
#[tokio::test]
async fn settle_within_cases_match_capture() {
    let fixture = barrier_fixture();
    for test_case in &fixture.settle_within {
        // What: Build a waiter expecting the never marker and this window.
        // Why: Only settlement or timeout may end a settle window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiter = { expectedPath: '/nonexistent/e2e-settle-window', expectedTimeout: windowMs, ... };
        // ```
        let mut waiter = RecordingWaiter {
            expected_path: PathBuf::from(NEVER_MARKER),
            expected_timeout: test_case.window_ms,
            expected_marker_present: false,
            expected_settled: test_case.is_settled,
            output: if test_case.output {
                MarkerWait::Settled
            } else {
                MarkerWait::Timeout
            },
        };
        // What: Call settleWithin with the case's settlement and window.
        // Why: The wrapper must map settled to true and timeout to false.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const settled = await settleWithin({ running, windowMs });
        // ```
        let settled: bool = settle_within(
            || {
                return test_case.is_settled;
            },
            test_case.window_ms,
            &mut waiter,
        )
        .await
        .expect("the settle wrapper succeeds");
        assert_eq!(settled, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Compare missing marker directory rejections with the captured error codes.
/// Why:
///  Creating a hold or release in an absent folder must fail like TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(holdAt(...)).rejects.toThrow();
/// ```
#[tokio::test]
async fn missing_marker_directory_rejections_match_capture() {
    let fixture = barrier_fixture();
    // What: Create a disposable root without a marker directory.
    // Why: Writing into an absent directory raises ENOENT.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = join(root, 'missing-markers');
    // ```
    let root = scratch_directory("concurrent-leftovers-barrier-missing-");
    let missing: PathBuf = root.path().join("missing-markers");
    for row in &fixture.rejections {
        assert!(row.rejected);
        // What: Read the captured error code.
        // Why: The boundary returns text and the test matches its operating-system class.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = row.errorCode;
        // ```
        let code: &str = row
            .error_code
            .as_deref()
            .expect("the capture records an error code");
        // What: Call the row's operation against the missing directory.
        // Why: Both hold and release writes must be rejected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = await action(...).catch((caught) => caught);
        // ```
        let error: String = if row.name == "holdAt" {
            hold_at(missing.as_path(), "tok", "pre-commit")
                .await
                .expect_err("the hold write into a missing directory is rejected")
        } else {
            release_at(missing.as_path(), "tok", "pre-commit")
                .await
                .expect_err("the release write into a missing directory is rejected")
        };
        assert!(error_mentions_code(error.as_str(), code), "{error}");
    }
}

/// What:
///  Check waiter failures propagate and a non-settled outcome maps to false.
/// Why:
///  The wrappers have error and mapping branches outside the captured outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(reached(...)).rejects.toThrow('waiter failed');
/// expect(await settleWithin(...)).toBe(false);
/// ```
#[tokio::test]
async fn waiter_errors_propagate_and_non_settled_maps_to_false() {
    let root = scratch_directory("concurrent-leftovers-barrier-branches-");
    // What: Call reached with a failing waiter.
    // Why: The error must reach the caller unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await reached(..., new FailingWaiter());
    // ```
    let mut failing = FailingWaiter;
    let error: String = reached(
        root.path(),
        "tok",
        "pre-commit",
        || {
            return false;
        },
        &mut failing,
    )
    .await
    .expect_err("the reached wrapper propagates waiter failure");
    assert_eq!(error, "waiter failed");
    // What: Call settleWithin with a failing waiter.
    // Why: That wrapper must also propagate the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await settleWithin(..., new FailingWaiter());
    // ```
    let settle_error: String = settle_within(
        || {
            return false;
        },
        25,
        &mut failing,
    )
    .await
    .expect_err("the settle wrapper propagates waiter failure");
    assert_eq!(settle_error, "waiter failed");
    // What: Call settleWithin with a waiter returning marker.
    // Why: Any outcome other than settled maps to false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await settleWithin(...)).toBe(false);
    // ```
    let mut marker_waiter = RecordingWaiter {
        expected_path: PathBuf::from(NEVER_MARKER),
        expected_timeout: 25,
        expected_marker_present: false,
        expected_settled: false,
        output: MarkerWait::Marker,
    };
    let mapped: bool = settle_within(
        || {
            return false;
        },
        25,
        &mut marker_waiter,
    )
    .await
    .expect("a marker outcome maps to false");
    assert!(!mapped);
}
