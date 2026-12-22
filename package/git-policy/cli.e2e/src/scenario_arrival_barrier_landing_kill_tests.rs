//! What:
//!  Captured-fixture controls for landing kills.
//! Why:
//!  The cases pin branch-move arrivals,
//!  stall and kill ordering,
//!  settlement reads and rejected inputs
//!  using recording stand-ins without signalling any real process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing_kill_cases.json controls
//! ```

use super::{
    LandingKillFuture,
    LandingKillService,
    LandingKillVictim,
    kill_when_landed,
    kill_when_landed_with,
};
use crate::concurrent_worker_test_support::fresh_root;
use crate::scenario_arrival_barrier_reference_fixtures::{
    fixture_repository,
    landing_kill_fixture,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::Duration;

/// What:
///  Recording service stand-in for landing kill cases.
/// Why:
///  It records the stall in the shared event order and can refuse the stall with a fixture message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { stall() { events.push('stall'); if (stallError) throw new Error(stallError); } }
/// ```
struct RecordingService {
    /// Shared event log recording stall and kill calls.
    events: Arc<Mutex<Vec<String>>>,
    /// Failure message when the stall must refuse.
    fail_message: Option<String>,
}

/// What:
///  Implementation of the service stall boundary for the recording stand-in.
/// Why:
///  The landing kill freezes the service before killing the victim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// service.stall()
/// ```
impl LandingKillService for RecordingService {
    /// What:
    ///  Record the stall and return the configured failure when present.
    /// Why:
    ///  The captured cases distinguish a stall refusal from a kill refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stall() { events.push('stall'); if (stallError) throw new Error(stallError); }
    /// ```
    fn stall(&self) -> Result<(), String> {
        self.events
            .lock()
            .expect("the event lock is healthy")
            .push(String::from("stall"));
        if let Some(message) = &self.fail_message {
            return Err(message.clone());
        }
        return Ok(());
    }
}

/// What:
///  Recording victim stand-in for landing kill cases.
/// Why:
///  It counts settlement reads,
///  records the kill call and can refuse the kill with a fixture message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { running: { isSettled() { settledCalls++; return isSettled; } }, kill() { events.push('kill'); ... } }
/// ```
struct RecordingVictim {
    /// Shared event log recording stall and kill calls.
    events: Arc<Mutex<Vec<String>>>,
    /// Whether the victim reports settlement.
    settled: bool,
    /// Failure message when the kill must refuse.
    fail_message: Option<String>,
    /// Number of settlement callback reads.
    settled_calls: AtomicU32,
}

/// What:
///  Implementation of the victim kill boundary for the recording stand-in.
/// Why:
///  The landing kill reads settlement during its branch wait and kills the victim after stalling service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// victim.running.isSettled(); victim.kill();
/// ```
impl LandingKillVictim for RecordingVictim {
    /// What:
    ///  Count one settlement read and return the configured flag.
    /// Why:
    ///  The captured cases pin how many times the wait observed settlement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isSettled() { settledCalls++; return isSettled; }
    /// ```
    fn is_settled(&self) -> bool {
        let _count: u32 = self.settled_calls.fetch_add(1, Ordering::SeqCst) + 1;
        return self.settled;
    }

    /// What:
    ///  Record the kill and return the configured failure when present.
    /// Why:
    ///  A kill refusal happens after the stall and must reach the caller unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kill() { events.push('kill'); if (killError) throw new Error(killError); }
    /// ```
    fn kill(&self) -> LandingKillFuture<'_> {
        let events: Arc<Mutex<Vec<String>>> = Arc::clone(&self.events);
        let failure: Option<String> = self.fail_message.clone();
        return Box::pin(async move {
            events
                .lock()
                .expect("the event lock is healthy")
                .push(String::from("kill"));
            if let Some(message) = failure {
                return Err(message);
            }
            return Ok(());
        });
    }
}

/// What:
///  Replay every captured killWhenLanded case.
/// Why:
///  Arrivals,
///  call order,
///  settlement reads and rejections must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.killWhenLanded) expect(actual).toEqual(testCase.output);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn kill_when_landed_cases_match_capture() {
    let fixture = landing_kill_fixture();
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(
        fixture.source.revision,
        "3e909bc1768f735e07e4d451267076a5b4a006cc"
    );
    assert!(fixture
        .source
        .files
        .iter()
        .any(|file| return file.ends_with("landing-kill-fixture.ts")));
    assert!(!fixture.normalization.note.is_empty());
    for test_case in &fixture.kill_when_landed {
        let scratch = fresh_root("scenario-arrival-barrier-kill-");
        let root = scratch.path();
        let common_dir: PathBuf = root.join("common");
        fs::create_dir_all(common_dir.join("refs").join("heads"))
            .expect("the loose reference directory is created");
        if let Some(content) = &test_case.input.branch_ref {
            fs::write(common_dir.join("refs").join("heads").join("main"), content)
                .expect("the loose branch reference is written");
        }
        let real_git: PathBuf = root.join("standin").join("realgit");
        let mut repository = fixture_repository(root, real_git, "main");
        repository.common_dir = common_dir;
        let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let service = RecordingService {
            events: Arc::clone(&events),
            fail_message: test_case.input.stall_error.clone(),
        };
        let victim = RecordingVictim {
            events: Arc::clone(&events),
            settled: test_case.input.is_settled,
            fail_message: test_case.input.kill_error.clone(),
            settled_calls: AtomicU32::new(0),
        };
        let outcome = if test_case.input.jump_clock {
            kill_when_landed_with(
                &repository,
                &service,
                &victim,
                test_case.input.from.as_str(),
                Duration::ZERO,
                Duration::ZERO,
            )
            .await
        } else {
            kill_when_landed(
                &repository,
                &service,
                &victim,
                test_case.input.from.as_str(),
            )
            .await
        };
        match &test_case.output.rejection {
            Some(expected_rejection) => {
                let message: String = match outcome {
                    Ok(_arrival) => panic!("the kill case must reject"),
                    Err(message) => message,
                };
                if let Some(code) = expected_rejection.code.as_deref() {
                    assert!(
                        crate::concurrent_leftovers_fixture::error_mentions_code(
                            message.as_str(),
                            code
                        ),
                        "{}: {message}",
                        test_case.name
                    );
                } else {
                    assert_eq!(message, expected_rejection.message, "{}", test_case.name);
                }
                assert!(test_case.output.arrival.is_none());
            }
            None => {
                let arrival = outcome.expect("the kill case succeeds");
                assert_eq!(
                    arrival.as_str(),
                    test_case
                        .output
                        .arrival
                        .as_deref()
                        .expect("a successful case records an arrival"),
                    "{}",
                    test_case.name
                );
            }
        }
        let recorded: Vec<String> = events
            .lock()
            .expect("the event lock is healthy")
            .clone();
        assert_eq!(recorded, test_case.output.events, "{}", test_case.name);
        assert_eq!(
            victim.settled_calls.load(Ordering::SeqCst),
            test_case.output.settled_calls,
            "{}",
            test_case.name
        );
    }
}
