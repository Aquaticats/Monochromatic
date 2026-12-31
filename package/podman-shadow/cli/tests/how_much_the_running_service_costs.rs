//! What:
//! Measures in turns the processor time the call-side state step adds to an ordinary call,
//! with a service running and without one,
//! beside the cost of recording the last use alone.
//! Why:
//! The brief asks what an ordinary call gets longer with the service running and without;
//! the record of the last use is what every qualifying call writes anyway,
//! so the ratio to it says what the service protocol itself adds.
//! The service that runs already starts no program:
//! the scenario inside a real manager checks that no second unit appears.

use monochromatic_empty_home as _;

/// Import the borrowed path type.
use std::path::Path;
/// Import the span of processor time and the wall clock.
use std::time::{
    Duration,
    SystemTime,
};

/// Import the turn comparison and what it asks of the caller.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import the bounds of the comparison.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the state steps under test.
use podman_shadow::lean::automatic_cleaning::service_state::{
    SERVICE_CHANGE_LOCK_FILE_NAME,
    note_a_use_and_claim_the_start,
    starting_is_recent,
    touch_last_use,
    try_to_hold_the_service_lifetime,
};

/// Counted rounds before the first verdict.
const TURNS: usize = 20;
/// Counted rounds at most.
const TURNS_AT_MOST: usize = 60;
/// The control's allowed spread against itself.
const MOST_SPREAD_OF_CONTROL: f64 = 1.25;
/// The most the call-side step may take as a multiple of recording the last use alone while a service runs,
/// one and a half times the highest measured ratio rounded up.
/// Measured 2026-12-27 on this machine in turns of thread processor time:
/// 2.436,
/// 2.447 and 2.422.
const MOST_TIMES_WITH_THE_SERVICE_RUNNING: f64 = 3.68;
/// The same while no service runs.
/// Measured 2026-12-27 on this machine in turns of thread processor time:
/// 2.689,
/// 2.628 and 2.624.
const MOST_TIMES_WITHOUT_A_SERVICE: f64 = 4.04;
/// Work per turn,
/// so a turn's processor time lies well above the clock's resolution.
const WORK_PER_TURN: usize = 50;

/// Reads this thread's processor time.
fn thread_cpu_time() -> Duration {
    let mut stamp: libc::timespec = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes the timespec through the pointer and has no other precondition.
    let code = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut stamp) };
    assert_eq!(code, 0, "clock_gettime failed");
    return Duration::new(
        u64::try_from(stamp.tv_sec).expect("seconds"),
        u32::try_from(stamp.tv_nsec).expect("nanoseconds"),
    );
}

/// One arm of the comparison:
/// the state step or the last-use record alone.
#[derive(Clone, Copy)]
enum Arm {
    /// Only the last-use record is written.
    RecordLastUse,
    /// The call-side step runs while a service holds the lifetime lock.
    WithServiceRunning,
    /// The call-side step runs while no service holds the lifetime lock.
    WithoutService,
}

/// The fixture of one comparison.
struct StateCost {
    /// The state folder of the comparison.
    folder: tempfile::TempDir,
}

/// Runs one arm `WORK_PER_TURN` times and answers the processor time it used.
fn one_turn(
    fixture: &StateCost,
    arm: Arm,
) -> Duration {
    let state: &Path = fixture.folder.path();
    let began: Duration = thread_cpu_time();
    for index in 0..WORK_PER_TURN {
        let now: SystemTime =
            SystemTime::now() + Duration::from_secs(u64::try_from(index).expect("index"));
        match arm {
            Arm::RecordLastUse => touch_last_use(state, now).expect("touch"),
            Arm::WithServiceRunning => {
                let _ = note_a_use_and_claim_the_start(state, now, &mut |_| return false)
                    .expect("state step");
            }
            Arm::WithoutService => {
                let _ = note_a_use_and_claim_the_start(state, now, &mut |_| return false)
                    .expect("state step");
            }
        }
    }
    return thread_cpu_time() - began;
}

/// Takes turns of the subject and the record-only control.
struct Comparison {
    /// The fixture both arms use.
    fixture: StateCost,
    /// The arm of the subject.
    subject: Arm,
}

/// Times one side of the comparison.
impl TimeASide for Comparison {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let arm: Arm = if side == Side::Subject {
            self.subject
        } else {
            Arm::RecordLastUse
        };
        return one_turn(&self.fixture, arm);
    }
}

/// What:
/// `the_comparison_fixture` prepares a state folder with one recorded use and a start marker,
/// so the arms run over the same files.
/// Why:
/// Each arm then pays the same directory and file work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = { folder: mkdtempSync(...), program: '/bin/true' };
/// ```
fn the_comparison_fixture() -> StateCost {
    let root: &Path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/target/test-folders"));
    std::fs::create_dir_all(root).expect("the test folder root");
    let folder: tempfile::TempDir = tempfile::tempdir_in(root).expect("a test folder");
    let now: SystemTime = SystemTime::now() - Duration::from_secs(3_600);
    touch_last_use(folder.path(), now).expect("last use");
    return StateCost {
        folder,
    };
}

/// What:
/// `hold_the_service_lock_while_the_subject_runs` takes the lifetime lock of the fixture,
/// runs the comparison,
/// and releases the lock.
/// Why:
/// The lock must stay held from before the first turn until after the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alive = tryToHoldTheServiceLifetime(state); compare(...); drop(alive);
/// ```
fn hold_the_service_lock_while_the_subject_runs(fixture: StateCost) {
    let alive = try_to_hold_the_service_lifetime(fixture.folder.path())
        .expect("lock")
        .expect("free");
    let mut comparison: Comparison = Comparison {
        fixture,
        subject: Arm::WithServiceRunning,
    };
    compare_two_programs(
        &mut comparison,
        Rounds {
            warm_up: 2,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_WITH_THE_SERVICE_RUNNING,
            most_control_spread: MOST_SPREAD_OF_CONTROL,
        },
    )
    .expect_within(
        "speed: the call-side state step with a service running against recording last use",
    );
    assert!(
        comparison
            .fixture
            .folder
            .path()
            .join(SERVICE_CHANGE_LOCK_FILE_NAME)
            .exists(),
        "the turns did not take the change lock"
    );
    drop(alive);
}

#[test]
fn a_call_with_the_service_running_costs_little_beside_recording_the_use() {
    let fixture: StateCost = the_comparison_fixture();
    hold_the_service_lock_while_the_subject_runs(fixture);
}

#[test]
fn a_call_without_a_service_costs_little_beside_recording_the_use() {
    let fixture: StateCost = the_comparison_fixture();
    let mut comparison: Comparison = Comparison {
        fixture,
        subject: Arm::WithoutService,
    };
    compare_two_programs(
        &mut comparison,
        Rounds {
            warm_up: 2,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_WITHOUT_A_SERVICE,
            most_control_spread: MOST_SPREAD_OF_CONTROL,
        },
    )
    .expect_within("speed: the call-side state step without a service against recording last use");
    assert!(
        starting_is_recent(comparison.fixture.folder.path(), SystemTime::now()),
        "the turns did not mark a start"
    );
}
