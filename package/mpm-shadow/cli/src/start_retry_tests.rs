//! Unit tests of the retry of a refused start:
//! every branch with an injected refusal and a recording pause,
//! so nothing waits,
//! one test per cause,
//! and one for the line a start that a later try started says.

use std::io::{
    Error,
    ErrorKind,
};
use std::path::Path;
use std::time::Duration;

use crate::start_retry::{
    BUSY_FILE_TERMS,
    EVERY_CAUSE_RETRIED,
    PROCESS_LIMIT_TERMS,
    RefusalCause,
    RetriedCauses,
    RetryReport,
    RetryTally,
    RetryTerms,
    cause_of,
    retry_line,
    retry_refused_start_with,
};

/// The refusal the system reports when it cannot create another process.
fn refusal() -> Error {
    return Error::from(ErrorKind::WouldBlock);
}

/// The refusal the kernel reports when a file a start needs is open for writing.
fn busy() -> Error {
    return Error::from(ErrorKind::ExecutableFileBusy);
}

/// A start that is refused `times` times and then succeeds with its own attempt number.
fn refused_then_ok(times: u32) -> impl FnMut() -> std::io::Result<u32> {
    let mut attempts: u32 = 0;
    return move || {
        attempts += 1;
        if attempts <= times {
            return Err(refusal());
        }
        return Ok(attempts);
    };
}

/// What:
/// The terms of a cause whose whole budget this test says,
/// so a test of the stopping rule does not depend on the shipped figures.
/// Why:
/// The rule that a pause which would overspend the budget is not taken is the same for both causes,
/// and a test that changed a shipped budget would pin the test instead of the rule.
fn terms_with_budget(budget: Duration) -> RetryTerms {
    return RetryTerms {
        budget,
        first_pause: PROCESS_LIMIT_TERMS.first_pause,
        longest_pause: PROCESS_LIMIT_TERMS.longest_pause,
    };
}

#[test]
fn a_start_that_works_the_first_time_pauses_never_and_reports_no_refusal() {
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut refused_then_ok(0),
    );
    assert_eq!(outcome.expect("the start works"), 1);
    assert!(pauses.is_empty());
    assert_eq!(
        report,
        RetryReport::default(),
        "neither cause refuses a start that works at once"
    );
}

#[test]
fn a_refused_start_is_tried_again_after_pauses_that_double() {
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut refused_then_ok(3),
    );
    assert_eq!(outcome.expect("the fourth try works"), 4);
    assert_eq!(pauses.len(), 3);
    assert_eq!(pauses[0], PROCESS_LIMIT_TERMS.first_pause, "{pauses:?}");
    assert_eq!(pauses[1], pauses[0] * 2, "{pauses:?}");
    assert_eq!(pauses[2], pauses[1] * 2, "{pauses:?}");
    assert_eq!(report.process_limit.refusals, 3);
    assert_eq!(report.process_limit.paused, pauses.iter().sum::<Duration>());
    assert_eq!(
        report.file_busy,
        RetryTally::default(),
        "a shortage of processes is not counted as a busy file"
    );
}

#[test]
fn pauses_stop_growing_at_the_longest_pause_and_the_total_stays_within_the_budget() {
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> { return Err(refusal()) },
    );
    let error = outcome.expect_err("the shortage outlasts the budget");
    assert_eq!(cause_of(&error), Some(RefusalCause::NoProcess), "{error}");
    assert!(
        report.process_limit.paused <= PROCESS_LIMIT_TERMS.budget,
        "{:?}",
        report.process_limit
    );
    let longest = pauses.iter().max().copied().expect("at least one pause");
    assert_eq!(longest, PROCESS_LIMIT_TERMS.longest_pause, "{pauses:?}");
    assert!(
        pauses
            .iter()
            .rev()
            .take(2)
            .all(|pause| return *pause == longest),
        "{pauses:?}"
    );
    assert_eq!(
        report.process_limit.refusals as usize,
        pauses.len() + 1,
        "the last refusal is not followed by a pause"
    );
    assert_eq!(report.process_limit.paused, pauses.iter().sum::<Duration>());
}

#[test]
fn a_start_refused_with_no_budget_fails_at_once_without_pausing() {
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        RetriedCauses {
            no_process: Some(terms_with_budget(Duration::ZERO)),
            file_busy: Some(terms_with_budget(Duration::ZERO)),
        },
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> { return Err(refusal()) },
    );
    assert!(outcome.is_err());
    assert!(pauses.is_empty());
    assert_eq!(report.process_limit.refusals, 1);
    assert_eq!(report.process_limit.paused, Duration::ZERO);
}

#[test]
fn any_other_start_error_is_returned_at_once_with_its_kind_and_no_pause() {
    for kind in [
        ErrorKind::NotFound,
        ErrorKind::PermissionDenied,
        ErrorKind::InvalidInput,
    ] {
        let mut pauses: Vec<Duration> = Vec::new();
        let mut attempts: u32 = 0;
        let (outcome, report) = retry_refused_start_with(
            EVERY_CAUSE_RETRIED,
            &mut |delay: Duration| pauses.push(delay),
            &mut || -> std::io::Result<()> {
                attempts += 1;
                return Err(Error::from(kind));
            },
        );
        assert_eq!(outcome.expect_err("not retried").kind(), kind);
        assert_eq!(attempts, 1, "{kind:?}");
        assert!(pauses.is_empty(), "{kind:?}");
        assert_eq!(report, RetryReport::default(), "{kind:?}");
    }
}

/// `EAGAIN` on Linux is errno 11 (named here,
/// not in the assertions).
#[cfg(target_os = "linux")]
const LINUX_EAGAIN: i32 = 11;

#[cfg(target_os = "linux")]
#[test]
fn the_systems_own_eagain_is_the_refusal_that_is_retried() {
    let error: Error = Error::from_raw_os_error(LINUX_EAGAIN);
    assert_eq!(cause_of(&error), Some(RefusalCause::NoProcess), "{error}");
    let mut pauses: Vec<Duration> = Vec::new();
    let mut attempts: u32 = 0;
    let (outcome, _report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || {
            attempts += 1;
            if attempts == 1 {
                return Err(Error::from_raw_os_error(LINUX_EAGAIN));
            }
            return Ok(attempts);
        },
    );
    assert_eq!(outcome.expect("the second try works"), 2);
    assert_eq!(pauses.len(), 1);
}

/// `ETXTBSY` on Linux is errno 26 (named here,
/// not in the assertions).
#[cfg(target_os = "linux")]
const LINUX_ETXTBSY: i32 = 26;

/// What:
/// The longest hold the busy-file record measured for a write descriptor a `fork` copied:
/// 1 to 3 ms.
/// Why:
/// The busy-file budget must carry that window,
/// and a test that compared it against a figure typed here instead of the record's would pin the test:
/// `doc/troubleshooting/chromapm-a-start-refused-because-the-program-is-being-written.md`,
/// section "The window a single-threaded probe cannot see".
const LONGEST_MEASURED_HOLD: Duration = Duration::from_millis(3);

/// The system's own busy-file refusal is tried again inside the busy file's own budget:
/// a start that the kernel really refuses that way is not given up on at once,
/// and the pauses it takes are the busy file's small ones,
/// never the ten milliseconds the process limit's first pause is.
#[cfg(target_os = "linux")]
#[test]
fn the_systems_own_text_file_busy_is_tried_again_inside_the_busy_files_own_budget() {
    let error: Error = Error::from_raw_os_error(LINUX_ETXTBSY);
    assert_eq!(error.kind(), ErrorKind::ExecutableFileBusy, "{error}");
    assert_eq!(cause_of(&error), Some(RefusalCause::FileBusy), "{error}");
    let mut pauses: Vec<Duration> = Vec::new();
    let mut attempts: u32 = 0;
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> {
            attempts += 1;
            return Err(Error::from_raw_os_error(LINUX_ETXTBSY));
        },
    );
    let refused: Error = outcome.expect_err("the file stays open for writing");
    assert_eq!(refused.kind(), ErrorKind::ExecutableFileBusy, "{refused}");
    assert!(
        attempts > 1,
        "a start refused as busy is tried again, and it was tried {attempts} time(s)"
    );
    assert!(!pauses.is_empty());
    assert_eq!(pauses[0], BUSY_FILE_TERMS.first_pause, "{pauses:?}");
    assert_eq!(report.file_busy.refusals, attempts);
    assert_eq!(report.file_busy.paused, pauses.iter().sum::<Duration>());
    assert_eq!(
        report.process_limit,
        RetryTally::default(),
        "a busy file is not counted as a shortage of processes"
    );
}

/// A start refused as busy and then free starts on a later try,
/// and the report says how often and how long the busy file's retry waited for it.
#[test]
fn a_start_refused_as_busy_that_then_starts_is_tried_again_after_the_busy_pauses() {
    let mut attempts: u32 = 0;
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<u32> {
            attempts += 1;
            if attempts <= 2 {
                return Err(busy());
            }
            return Ok(attempts);
        },
    );
    assert_eq!(outcome.expect("the third try starts it"), 3);
    assert_eq!(
        pauses,
        vec![BUSY_FILE_TERMS.first_pause, BUSY_FILE_TERMS.first_pause * 2],
        "the busy file's pauses double from its own first pause"
    );
    assert_eq!(report.file_busy.refusals, 2);
    assert_eq!(report.file_busy.paused, pauses.iter().sum::<Duration>());
    assert_eq!(
        report.process_limit,
        RetryTally::default(),
        "the process limit's budget was not touched"
    );
}

/// A start that stays busy ends after the busy file's budget and not before it:
/// the pauses it took fit in the budget,
/// the pause that would come next does not,
/// and the total carries the longest hold the record measured.
#[test]
fn a_start_that_stays_busy_gives_up_after_the_busy_budget_and_not_before() {
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> { return Err(busy()) },
    );
    let refused: Error = outcome.expect_err("the file stays open for writing");
    assert_eq!(refused.kind(), ErrorKind::ExecutableFileBusy, "{refused}");
    let total: Duration = pauses.iter().sum();
    assert_eq!(report.file_busy.paused, total);
    assert!(
        total <= BUSY_FILE_TERMS.budget,
        "{total:?} is more than the budget {:?}",
        BUSY_FILE_TERMS.budget
    );
    let last: Duration = *pauses
        .last()
        .expect("the start was tried again at least once");
    let next_pause: Duration = (last * 2).min(BUSY_FILE_TERMS.longest_pause);
    assert!(
        total + next_pause > BUSY_FILE_TERMS.budget,
        "the loop stopped with room for one more pause of {next_pause:?}: {total:?} of {:?}",
        BUSY_FILE_TERMS.budget
    );
    assert!(
        total >= LONGEST_MEASURED_HOLD,
        "a start waits {total:?} of pauses, which does not carry the {LONGEST_MEASURED_HOLD:?} the record measured"
    );
    assert_eq!(
        report.file_busy.refusals as usize,
        pauses.len() + 1,
        "the last refusal is not followed by a pause"
    );
}

/// The process limit's retry is unchanged by the busy file's:
/// a busy refusal that comes first takes the busy file's first pause,
/// and the shortage that follows keeps its own budget,
/// its own ten milliseconds and its own doubling.
#[cfg(target_os = "linux")]
#[test]
fn the_process_limit_retry_keeps_its_own_budget_and_pauses_beside_a_busy_refusal() {
    let mut attempts: u32 = 0;
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        EVERY_CAUSE_RETRIED,
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> {
            attempts += 1;
            if attempts == 1 {
                return Err(Error::from_raw_os_error(LINUX_ETXTBSY));
            }
            return Err(refusal());
        },
    );
    let refused: Error = outcome.expect_err("the shortage outlasts the budget");
    assert_eq!(refused.kind(), ErrorKind::WouldBlock, "{refused}");
    assert_eq!(
        report.file_busy,
        RetryTally {
            refusals: 1,
            paused: BUSY_FILE_TERMS.first_pause,
            // The failure came at the second refusal, from the process limit's giving up:
            // the busy cause's own wait is what its one refusal and the try after it took,
            // which this control does not pin beyond it being no longer than the whole loop.
            waited: report.file_busy.waited,
        }
    );
    assert_eq!(
        pauses[0], BUSY_FILE_TERMS.first_pause,
        "the busy file's own first pause: {pauses:?}"
    );
    assert_eq!(
        pauses[1], PROCESS_LIMIT_TERMS.first_pause,
        "the process limit's own first pause: {pauses:?}"
    );
    assert_eq!(pauses[2], PROCESS_LIMIT_TERMS.first_pause * 2, "{pauses:?}");
    assert!(
        report.process_limit.paused <= PROCESS_LIMIT_TERMS.budget,
        "{:?}",
        report.process_limit
    );
    assert_eq!(
        report.process_limit.refusals as usize,
        pauses.len(),
        "every pause after the busy one belongs to a refusal for lack of processes"
    );
}

/// A cause the caller leaves out is explained at once:
/// no pause,
/// no count,
/// and the error keeps its own kind.
#[test]
fn a_cause_left_out_is_reported_at_once_with_no_pause() {
    let mut attempts: u32 = 0;
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report) = retry_refused_start_with(
        RetriedCauses {
            no_process: None,
            file_busy: Some(BUSY_FILE_TERMS),
        },
        &mut |delay: Duration| pauses.push(delay),
        &mut || -> std::io::Result<()> {
            attempts += 1;
            return Err(refusal());
        },
    );
    assert_eq!(
        outcome.expect_err("not retried").kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(attempts, 1);
    assert!(pauses.is_empty(), "{pauses:?}");
    assert_eq!(report, RetryReport::default());
}

/// A start that a later try started says so for the cause it was refused for,
/// with the count and the wait the retry measured,
/// and says nothing at all when it was not refused.
#[test]
fn a_start_that_a_later_try_worked_says_so_for_each_cause_and_nothing_without_a_refusal() {
    let program: &Path = Path::new("/repo/.cache/toolchain-bin/fixture-tool");
    let refusals: u32 = 3;
    // What:
    // the measured wait this control says the start took,
    // which is longer than the pauses because each pause promises at least the time it asks for.
    // Why:
    // The line has to name the two figures apart,
    // and this is the state in which they differ.
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredWait = THE_PAUSES_ASKED_FOR + 3;
    // ```
    let measured_wait: Duration =
        PROCESS_LIMIT_TERMS.first_pause * refusals + Duration::from_millis(3);
    let no_process: RetryTally = RetryTally {
        refusals,
        paused: PROCESS_LIMIT_TERMS.first_pause * refusals,
        waited: measured_wait,
    };
    assert_eq!(
        retry_line(program, RefusalCause::NoProcess, &no_process).expect("a line for the refusal"),
        format!(
            "chromapm: starting {} was refused {refusals} times for lack of processes; it started {} ms after the first refusal, of which {} ms were the pauses it asked for",
            program.display(),
            measured_wait.as_millis(),
            no_process.paused.as_millis()
        )
    );
    let file_busy: RetryTally = RetryTally {
        refusals,
        paused: BUSY_FILE_TERMS.first_pause * refusals,
        waited: measured_wait,
    };
    assert_eq!(
        retry_line(program, RefusalCause::FileBusy, &file_busy).expect("a line for the refusal"),
        format!(
            "chromapm: starting {} was refused {refusals} times because a file it needs was open for writing by another process; it started {} ms after the first refusal, of which {} ms were the pauses it asked for",
            program.display(),
            measured_wait.as_millis(),
            file_busy.paused.as_millis()
        )
    );
    assert_eq!(
        retry_line(program, RefusalCause::NoProcess, &RetryTally::default()),
        None,
        "a start no cause refused says nothing"
    );
}

/// What:
/// The line about a start that a later try worked states the wait that really passed,
/// not the pauses the retry asked for.
/// Why:
/// L-7:
/// the line said "it started after N ms of waiting" where N was the sum of the pauses it asked for,
/// and `std::thread::sleep` promises only at least the time it is given,
/// so on a loaded host the run took longer than the number a person was handed.
/// This control makes a pause take four times what it asked for,
/// which is the state a loaded host reaches,
/// and holds the line to the figure the run really took.
#[test]
fn the_line_states_the_wait_that_happened_and_not_the_pauses_it_asked_for() {
    // What:
    // how long the pause this control injects really takes,
    // four times the millisecond the terms ask for.
    // Why:
    // The difference between the asked and the taken is the whole finding,
    // and a pause that slept exactly as asked would hide it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const the_pause_this_control_takes = BUSY_FILE_TERMS.first_pause * 4;
    // ```
    let the_pause_this_control_takes: Duration = BUSY_FILE_TERMS.first_pause * 4;
    // What:
    // a start the busy file's cause refuses once and then starts.
    // Why:
    // One refusal is enough for one pause, and the line is about one cause and its own wait.
    // In TS you'd write (pseudocode):
    // ```ts
    // let attempts = 0; const start = () => { attempts += 1; if (attempts === 1) throw busy(); return 'started'; };
    // ```
    let mut attempts: u32 = 0;
    let mut start = move || -> std::io::Result<&'static str> {
        attempts += 1;
        if attempts == 1 {
            return Err(busy());
        }
        return Ok("started");
    };
    let (outcome, report) = retry_refused_start_with(
        RetriedCauses {
            no_process: None,
            file_busy: Some(BUSY_FILE_TERMS),
        },
        &mut |_asked: Duration| std::thread::sleep(the_pause_this_control_takes),
        &mut start,
    );
    assert_eq!(outcome.expect("the second try starts"), "started");
    // What:
    // the two figures the retry counted,
    // the pause it asked for and the wait it measured.
    // Why:
    // The first is what the budget holds and the second is what a person waited;
    // a line that printed the first as the second is the finding.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(report.fileBusy.paused).toBe(BUSY_FILE_TERMS.first_pause);
    // expect(report.fileBusy.waited).toBeGreaterThanOrEqual(the_pause_this_control_takes);
    // ```
    assert_eq!(
        report.file_busy.paused, BUSY_FILE_TERMS.first_pause,
        "the pause asked for one millisecond: {:?}",
        report.file_busy
    );
    assert!(
        report.file_busy.waited >= the_pause_this_control_takes,
        "the wait measured at least the {the_pause_this_control_takes:?} the pause really took: {:?}",
        report.file_busy
    );
    assert!(
        report.file_busy.waited > report.file_busy.paused,
        "the wait is longer than the pauses inside it: {:?}",
        report.file_busy
    );
    // What:
    // the line the shim prints about this start,
    // which has to carry both figures.
    // Why:
    // The line is what a person reads, and a figure that is only in a struct reaches nobody.
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = retryLine(program, RefusalCause.FileBusy, report.fileBusy);
    // expect(line).toContain(`${report.fileBusy.waited} ms after the first refusal, of which ${report.fileBusy.paused} ms were the pauses it asked for`);
    // ```
    let program: &Path = Path::new("/repo/.cache/toolchain-bin/fixture-tool");
    let line: String = retry_line(program, RefusalCause::FileBusy, &report.file_busy)
        .expect("a line for the refusal");
    let expected: String = format!(
        "it started {} ms after the first refusal, of which {} ms were the pauses it asked for",
        report.file_busy.waited.as_millis(),
        report.file_busy.paused.as_millis()
    );
    assert!(line.contains(&expected), "{line}");
}
