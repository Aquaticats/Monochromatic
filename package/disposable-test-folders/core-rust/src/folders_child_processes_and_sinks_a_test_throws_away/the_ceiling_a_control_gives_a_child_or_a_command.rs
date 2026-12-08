//! What:
//!  The bounds this library's controls give their waits,
//!  and the one wait for a child that ends the child at its ceiling.
//! Why:
//!  A control that waited on a child or on a command with no bound held the whole suite when that child
//!  never answered,
//!  and a file of this library names no part of the program whose tests use it,
//!  so the bounds and the wait itself stand here rather than in the program's own helpers.
//!  One wait serves every file of the folder:
//!  a second copy would be a second answer to "when does a child of a test end".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = waitWithin(child, CHILD_TEST_DEADLINE);   // throws at the ceiling, naming what it waited for
//! const ran = finishedWithinAt(FIXTURE_GIT_BOUND, () => command.output());
//! ```

/// How long one command a control builds may run before the control gives the wait up.
/// Why sixty:
///  The same bound the binary-level controls give one fixture Git run
/// (`NATIVE_GIT_BOUND_SECONDS`),
/// and for the same measurement:
/// the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
/// (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
/// so sixty is more than ten times it.
///  It stood in the program's fixture-Git bounds until the folder this file stands in became a library,
///  and the program's own file re-exports it from here,
///  so the crate keeps one spelling of one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const FIXTURE_GIT_BOUND = Duration.seconds(60);
/// ```
pub const FIXTURE_GIT_BOUND: std::time::Duration = std::time::Duration::from_secs(60);

/// How long a child a control has just killed is given to be reaped.
/// Why five seconds:
///  The grace the wrapper's own stop of a push gives a child it killed
/// (`push/child_watch_clock_marks_and_stopping.rs`),
///  and that file records its own citation as partial:
///  the helpers of a stopped push were measured to outlive it for 60 seconds and empty tracking-ref locks
///  appeared about 37 seconds after a stop,
///  which justify the kill and the sweep and not this span,
///  and no measurement of how long a killed program takes to go exists.
///  It is an open question for the owner,
/// kept here so this library and the program give a killed child one grace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const A_KILLED_CHILD_IS_GIVEN = Duration.seconds(5);
/// ```
pub const A_KILLED_CHILD_IS_GIVEN: std::time::Duration = std::time::Duration::from_secs(5);

/// How often a wait looks at its child.
///  A child that ends is noticed within this,
/// and the wait costs one look per interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const LOOK_EVERY = Duration.milliseconds(10);
/// ```
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(10);

/// What:
///  Waits for `child` to end,
/// but no longer than `ceiling`;
/// past it the child is killed,
/// given `A_KILLED_CHILD_IS_GIVEN` to go,
/// and an error naming what was waited for is returned.
/// Why:
///   The caller owns the child and has not reaped it,
/// so the kill reaches the child and never a number that was reused after it was reaped.
///  A child in a call the kernel has not returned from cannot end until the kernel lets it go,
/// so the wait after the kill is the grace and no more,
/// and the sentence says which ceiling ran out and that the child was left to the system.
///  The child is not lost:
/// it stays unreaped in this process until the system reaps it when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitWithin(child: Child, ceiling: Duration): ExitStatus; // throws at the ceiling
/// ```
pub fn wait_within(
    mut child: std::process::Child,
    ceiling: std::time::Duration,
) -> std::io::Result<std::process::ExitStatus> {
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        let left: std::time::Duration = ceiling.saturating_sub(began.elapsed());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(LOOK_EVERY));
    }
    // What: the ceiling is the end of waiting, so the child is asked to go and given the grace to be reaped in.
    // Why:  a child the kernel holds must not hold the suite, and the sentence below is what the control fails with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill();
    // ```
    let _asked: std::io::Result<()> = child.kill();
    let grace: std::time::Instant = std::time::Instant::now();
    loop {
        if let Some(_status) = child.try_wait()? {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "the child a control started did not end within {ceiling:?}, so it was killed, and it ended at the \
                     kill: what waits for it in the control must be given more room than that on this host"
                ),
            ));
        }
        if grace.elapsed() >= A_KILLED_CHILD_IS_GIVEN {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "the child a control started did not end within {ceiling:?}, so it was killed, and it was not reaped \
                     within {A_KILLED_CHILD_IS_GIVEN:?} of the kill: it is in a call the kernel has not returned from, so \
                     it is left to the system, which reaps it when this process ends"
                ),
            ));
        }
        std::thread::sleep(LOOK_EVERY);
    }
}
