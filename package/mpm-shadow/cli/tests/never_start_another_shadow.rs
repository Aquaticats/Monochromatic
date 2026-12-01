//! What:
//! End-to-end tests of the rule "a shadow never starts a shadow,
//! of any version,
//! as its real `mpm`".
//! Each test builds a disposable `PATH` of shadow copies,
//! launcher records and real programs,
//! starts the built `mpm-shadow` under the name `mpm`,
//! and gives it a deadline.
//! Why:
//! Two shadows at different paths used to choose each other as the real tool (measured 2026-11-07 for `search-shadow`:
//! about 105 starts per second under `strace`).
//! A test of such a loop must itself never wait without end,
//! so every run here is polled against a deadline and killed when it passes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await runWithDeadline(spawn(join(first, 'mpm'), [...]), LOOP_BOUND);
//! assert(outcome.kind === 'finished');
//! ```

/// What:
///     `#[path = "..."]` names the file a module is read from;
///     what every test here shares lives in
///     `tests/never_start_another_shadow/fixtures_and_bounded_runs.rs`.
/// Why:
///     One test binary links the built shadow once,
///     so the fixtures that build a `PATH` of it are compiled once and shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from './never_start_another_shadow/fixtures_and_bounded_runs';
/// ```
#[path = "never_start_another_shadow/fixtures_and_bounded_runs.rs"]
mod fixtures_and_bounded_runs;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// The runs that show a shadow never starts another shadow,
/// whichever way it meets one.
#[path = "never_start_another_shadow/shadows_that_must_not_start_each_other.rs"]
mod shadows_that_must_not_start_each_other;

/// The one line a copy prints when the account that ran it cannot read the program's own file.
#[path = "never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs"]
mod a_copy_that_cannot_read_its_own_file;

/// What:
///     The runs that drive the count which caps a chain of shadow starts to its cap,
///     and the way out that cap's line prints.
/// Why:
///     The cap is only reachable where fewer than four `mpm` starts stand behind the marker,
///     so no other test of this binary reaches it:
///     the ring above ends on the nesting count first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './never-start-another-shadow/the-cap-of-starts-end-to-end';
/// ```
#[path = "never_start_another_shadow/the_cap_of_starts_end_to_end.rs"]
mod the_cap_of_starts_end_to_end;

/// The runs that show a launcher's record never leads back to a launcher.
#[path = "never_start_another_shadow/launchers_that_must_not_start_themselves.rs"]
mod launchers_that_must_not_start_themselves;
