//! What:
//!  The shape of a control whose child says what it has done and then waits to be ended:
//!  one bounded wait for the child's first report line,
//!  and one read of the child's own result once its end is asked for.
//! Why:
//!  `child_test_process` waits for a child that runs to its end on its own,
//!  and a control whose child must stay alive while the control judges something in this process cannot use it:
//!  the point of such a child is that it holds a state this process reads before the child is ended.
//!  So the child writes one line naming the state it reached,
//!  the control waits for that line and then judges,
//!  and the child's end is asked for by ending its input.
//!  The line is waited for with the kernel's own readiness,
//!  so a host that wakes this control's thread late still reads the line the child wrote before it waited,
//!  and the child's result is checked by `child_test_process`'s own reading of one passing test,
//!  so a name that matched no test fails here instead of passing a run that proved nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = waitUntilAChildReports(child, pipe, (line) => line.startsWith('the writer'), CHILD_TEST_DEADLINE); // undefined at the deadline, or once the child ends
//! child.stdin.end();
//! passedAfterBeingTold(child, pipe, 'mod::tests::the_inner_half'); // throws unless exactly one test passed
//! ```

/// What:
///  `Read` is how bytes come out of the child's pipe.
/// Why:
///  The report line is read one byte at a time,
///  so nothing the child wrote after its line is taken by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pipe.read(buffer);
/// ```
use std::io::Read as _;
/// What:
///  `AsRawFd` is the trait that turns a handle into the number the kernel calls take.
/// Why:
///  `libc::poll` takes a number,
///  not a handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pipe.fd;
/// ```
use std::os::fd::AsRawFd as _;
/// What:
///  `Child` is a running process,
///  `ChildStdout` the pipe that carries the line the child reports itself on,
///  `Output` its ending with both streams,
///  and `ExitStatus` that ending alone.
/// Why:
///  This file waits for one,
///  reads the pipe the child wrote its line into,
///  and answers what the others hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdout,
    ExitStatus,
    Output,
};
/// What:
///  `Duration` is a span of time,
///  and `Instant` a moment on the monotonic clock.
/// Why:
///  The wait for the report and the wait for the child's end are bounded by a span measured from a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = deadline - (Date.now() - began);
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long a child of this file may take to end once its end is asked for,
///  how often a wait looks at the child again,
///  the one check that a child ran exactly one passing test,
///  and the one read of what a pipe still holds once its writer ended.
/// Why:
///  All four are the facts `child_test_process` waits and checks with,
///  so a control that reads a child of its own judges it the crate's one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { CHILD_TEST_DEADLINE, LOOK_EVERY, theOneTestItRanPassed, whatThePipeHolds } from './child_test_process';
/// ```
use super::child_test_process::{
    CHILD_TEST_DEADLINE,
    LOOK_EVERY,
    the_one_test_it_ran_passed,
    what_the_pipe_holds,
};
/// What:
///  The crate's own wait for a child,
///  given the ceiling it ends the child at,
///  and the grace it gives a child it has just killed to be reaped in.
/// Why:
///  A child the kernel never lets go holds the run for ever,
///  and this file's own reap runs after it ended the child itself,
///  so the grace the crate's wait allows a killed child is the span that reap owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitWithin } from '../process/child-waited-for-within-a-ceiling';
/// // import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping';
/// ```
use git_policy_cli::process::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is how long a child that was just killed gets to be reaped,
///  which is the same span the crate's own stop of a child allows.
/// Why:
///  Passing a `Duration` of this file's own would be a number a control picked,
///  where this is the crate's own bound for exactly this wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const STOP_GRACE = Duration.seconds(5);
/// ```
use git_policy_cli::push::child_watch_clock_marks_and_stopping::STOP_GRACE;

/// What:
///  Wait,
///  within `deadline` of `began`,
///  for the child to write one line `report` accepts,
///  and answer that line.
///  Nothing when the window ran out,
///  and nothing once the child has ended without writing one.
/// Why:
///  A control has to know the child reached the state it needs before it judges that state,
///  and a child that failed is reported with its own words at once rather than after the whole window,
///  which is what the look at the child on the pipe's end gives.
/// Gotcha:
///  The line is read one byte at a time after the kernel says the pipe has bytes,
///  so the bytes the child writes after its line are left for the read of the child's own result,
///  and a control's report line therefore holds the first newline the child writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilAChildReports(child, pipe, report, deadline, began = Date.now()) {
///   const line = [];
///   for (;;) {
///     const left = deadline - (Date.now() - began);
///     if (left <= 0) return undefined;
///     if (poll(pipe.fd, POLLIN, left) === 0) return undefined;  // the kernel says nothing arrived in the window
///     const [byte] = pipe.read(1);
///     if (byte === undefined) { child.reap(); return undefined; }          // the pipe ended: the child is going or gone
///     if (byte === '\n') { const text = line.join('').trimEnd(); line.length = 0; if (report(text)) return text; continue; }
///     line.push(byte);
///   }
/// }
/// ```
pub(crate) fn wait_until_a_child_reports(
    child: &mut Child,
    pipe: &mut ChildStdout,
    mut report: impl FnMut(&str) -> bool,
    deadline: Duration,
    began: Instant,
) -> Option<String> {
    // The bytes of the line being read, which are cleared once a whole line has been judged.
    let mut line: Vec<u8> = Vec::new();
    loop {
        // The window left, as the whole milliseconds `libc::poll` takes; a bound past that is asked in full.
        let left: Duration = deadline.saturating_sub(began.elapsed());
        if left.is_zero() {
            return None;
        }
        // What: `libc::pollfd` is one question about one descriptor: `events` is what to wait for and `revents` is
        //        what the kernel answered, and `POLLHUP` says the child's end of the pipe is gone.
        // Why: the question is whether the child's next byte is there, so nothing of this process's own timing decides
        //      when the child is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const question = { fd: pipe.fd, events: POLLIN, answered: 0 };
        // ```
        let mut asked: libc::pollfd = libc::pollfd {
            fd: pipe.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // What: `libc::poll` waits until the descriptor is ready or the milliseconds run out, and answers how many
        //        descriptors were ready.
        // Why: an answer of zero is the window spent, which this wait reports as nothing seen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answered = poll([question], leftMilliseconds);
        // ```
        // SAFETY: `poll` reads the one question it is given, writes its answer into the same entry, and touches no
        //  memory beyond it; `asked.fd` is a descriptor the caller's `pipe` owns.
        let answered: libc::c_int = unsafe {
            let milliseconds: libc::c_int =
                libc::c_int::try_from(left.as_millis()).unwrap_or(libc::c_int::MAX);
            libc::poll(&mut asked, 1, milliseconds)
        };
        if answered < 0 {
            let error: std::io::Error = std::io::Error::last_os_error();
            // A signal this process received ends the wait early and says nothing about the child, so the same
            // question is asked again with the window that is left.
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            panic!("the line a control's child writes could not be waited for: {error}");
        }
        if answered == 0 {
            return None;
        }
        let mut one: [u8; 1] = [0];
        // What: `read` takes the one byte that is there and answers how many it took, or zero at the pipe's end.
        // Why: one byte at a time leaves every byte after the line for the read of the child's own result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = pipe.read(one);
        // ```
        match pipe.read(&mut one) {
            Ok(0) => {
                // The pipe ended, so the child is going or gone: it is looked at once so its ending is collected
                // here, and the caller reads its own words with `passed_after_being_told`.
                let _ended: std::io::Result<Option<ExitStatus>> = child.try_wait();
                return None;
            }
            Ok(_taken) => {}
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => panic!("the line a control's child writes was read to its end: {error}"),
        }
        if one[0] == b'\n' {
            // What: `String::from_utf8_lossy` reads the bytes as text, replacing any byte that is not UTF-8, and
            //        `trim_end` takes the line's own carriage return and spaces off its end.
            // Why: a report line is this crate's own ASCII, so nothing is lost, and a mangled byte still names a line
            //      this control refuses rather than a panic here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = new TextDecoder().decode(bytes).trimEnd();
            // ```
            let text: String = String::from_utf8_lossy(line.as_slice())
                .trim_end()
                .to_string();
            line.clear();
            if report(text.as_str()) {
                // What: `Some(text)` is the present variant of `Option`, wrapping the line the child wrote.
                // Why: the caller reads the state the child named out of that text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return text;
                // ```
                return Some(text);
            }
            continue;
        }
        line.push(one[0]);
    }
}

/// What:
///  Read what a child said once its end is asked for,
///  and fail the control unless that child ran exactly one test and passed it.
/// Why:
///  A child that ran no test ends successfully and proves nothing,
///  and the check that it ran one is `child_test_process`'s own,
///  so this file adds the wait and the reading and never a second rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passedAfterBeingTold(child, pipe, 'mod::tests::the_inner_half'); // throws with both streams when it failed
/// ```
pub(crate) fn passed_after_being_told(
    mut child: Child,
    pipe: ChildStdout,
    name: &str,
) -> Output {
    let began: Instant = Instant::now();
    let status: ExitStatus = loop {
        if let Some(status) = child.try_wait().expect("the child's status") {
            break status;
        }
        if began.elapsed() >= CHILD_TEST_DEADLINE {
            // The child is killed and then reaped, so the group the thread's fixtures own holds no process the
            // control lost.
            let _killed: std::io::Result<()> = child.kill();
            // What: `wait_within(child, STOP_GRACE)` is the crate's own wait for a child, given the grace it gives a
            //       child that was just killed.
            // Why:  the child is already gone or the kernel is holding it, and a bare `wait()` on a child the kernel
            //       never lets go would hold this run for ever; a child still there at the grace is handed to the
            //       crate's reaper and the error below says what was waited for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reaped = waitWithin(child, STOP_GRACE);
            // ```
            let _reaped: std::io::Result<ExitStatus> = wait_within(child, STOP_GRACE);
            panic!(
                "the child test {name} did not end within {} s of its end being asked for, so it was killed",
                CHILD_TEST_DEADLINE.as_secs_f64()
            );
        }
        std::thread::sleep(LOOK_EVERY);
    };
    // What: the child's two streams, read once it is gone: the standard output with the report line it wrote and then
    //       its test's own words, and the standard error where a failure explains itself.
    // Why: a test that failed has to be reported with what it said, which is the whole point of waiting for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = { status, stdout: drain(pipe), stderr: drain(child.stderr) };
    // ```
    let output: Output = Output {
        status,
        stdout: what_the_pipe_holds(Some(pipe)),
        stderr: what_the_pipe_holds(child.stderr.take()),
    };
    the_one_test_it_ran_passed(name, &output);
    return output;
}
