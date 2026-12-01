//! What:
//! Controls for what a sweep puts on the run's own standard error:
//! one line per scope it stopped,
//! one line when the manager could not be reached,
//! and nothing otherwise.
//! Why:
//! `eprintln!` writes to the descriptor the process inherited,
//! so a test cannot read those lines from inside the process that wrote them.
//! Each control below is the same test started again in a child process with both streams captured,
//! which is how a person reads them;
//! the stand-ins are the ones `control_group_sweep_tests.rs` writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('what the sweep prints', () => { it('stops a scope in one line', ...) })
//! ```

/// What:
/// `use std::fs;` imports the file-system calls that plant a manager which cannot be reached.
/// Why:
/// The third control makes the stand-in answer like a manager that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The slice and the units are named as paths inside the test's own directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::PathBuf;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The child that runs this test again is given a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use crate::control_group::sweep::{SweepSettings, sweep_once};` imports the step a person hears from.
/// Why:
/// The line a run prints is the line `sweep_once` prints,
/// so the child drives that very function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepOnce } from 'crate/control_group/sweep';
/// ```
use crate::control_group::sweep::{
    SweepSettings,
    sweep_once,
};
/// The fixtures the sweep's own controls wrote,
/// reused here instead of a second copy.
use crate::control_group::sweep::tests::{
    StandInManager,
    a_group,
    a_unit,
    settings,
    stand_in,
};
/// What:
/// `use crate::test_scratch::probe_test_in_a_child::{is_the_child, the_same_test_in_a_child};` imports the re-run.
/// Why:
/// The child does the work and the parent reads what it wrote,
/// and `is_the_child` keeps the child from starting a third process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isTheChild, theSameTestInAChild } from 'crate/test_scratch/probe_test_in_a_child';
/// ```
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
/// The crate's own scratch directory,
/// under the build directory and never `/tmp`.
use crate::test_scratch::scratch;

/// What:
/// `fn one_sweep_with(directory: &std::path::Path, plant: impl FnOnce(&StandInManager, &PathBuf))` writes the stand-ins
/// in `directory`,
/// lets `plant` add the units the sweep will meet,
/// and runs the sweep once.
/// Why:
/// The three controls differ only in what the manager lists,
/// so the arrangement is written once and each control states its own units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneSweepWith(directory: string, plant: (manager: StandInManager, slice: string) => void): void
/// ```
fn one_sweep_with(
    directory: &std::path::Path,
    plant: impl FnOnce(&StandInManager, &PathBuf),
) {
    let manager: StandInManager = stand_in(directory);
    let slice: PathBuf = directory.join("a-slice");
    fs::create_dir_all(&slice).expect("make the slice");
    plant(&manager, &slice);
    let armed: SweepSettings = settings(&manager, &slice);
    crate::control_group::sweep::arm_sweep_for_test(Some(armed.clone()));
    sweep_once(&armed);
    crate::control_group::sweep::arm_sweep_for_test(None);
}

/// The first control:
/// a scope the sweep judged abandoned reaches the run's standard error as one line naming it and the fact it was
/// judged by.
#[test]
fn a_scope_it_stops_is_one_line_on_the_run_s_own_standard_error() {
    if is_the_child() {
        let root: tempfile::TempDir = scratch();
        one_sweep_with(root.path(), |manager, slice| {
            let unit: &str = "cargo-shadow-one-line.scope";
            a_unit(manager, unit, "inactive", 0);
            a_group(slice, unit, 0, 1);
        });
        return;
    }
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    let lines: Vec<&str> = heard
        .lines()
        .filter(|line| {
            return line.starts_with("cargo-shadow: ");
        })
        .collect();
    assert_eq!(lines.len(), 1, "the run said {lines:?}");
    assert!(
        lines[0].contains("cargo-shadow-one-line.scope")
            && lines[0].contains("stopped the scope")
            && lines[0].contains("held a process"),
        "the line does not name the unit and why it was judged abandoned: {}",
        lines[0]
    );
}

/// A second control:
/// a run whose sweep finds nothing to stop says nothing at all,
/// and it still asks the manager.
#[test]
fn a_run_whose_sweep_finds_nothing_says_nothing() {
    if is_the_child() {
        let root: tempfile::TempDir = scratch();
        one_sweep_with(root.path(), |manager, slice| {
            let unit: &str = "cargo-shadow-someone-else-is-building.scope";
            // A quarter of the grace old and empty: a leftover of that age cannot be told from one the manager
            // was handed a moment ago, so the sweep leaves it.
            a_unit(manager, unit, "active", 999_990_000);
            a_group(slice, unit, 0, 0);
        });
        return;
    }
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    assert!(
        !heard.contains("cargo-shadow:"),
        "a sweep that stopped nothing still said: {heard}"
    );
}

/// A third control:
/// a manager that cannot be reached is one line on the run's standard error,
/// and no unit is stopped for it.
#[test]
fn a_manager_that_cannot_be_reached_is_one_line() {
    if is_the_child() {
        let root: tempfile::TempDir = scratch();
        one_sweep_with(root.path(), |manager, slice| {
            let unit: &str = "cargo-shadow-unreachable.scope";
            a_unit(manager, unit, "inactive", 0);
            a_group(slice, unit, 0, 1);
            fs::write(&manager.unreachable, "").expect("make the manager unreachable");
        });
        return;
    }
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    let lines: Vec<&str> = heard
        .lines()
        .filter(|line| {
            return line.starts_with("cargo-shadow: ");
        })
        .collect();
    assert_eq!(lines.len(), 1, "the run said {lines:?}");
    assert!(
        lines[0].contains("were not looked for")
            && lines[0].contains("Argument list too long")
            && !lines[0].contains("stopped the scope"),
        "the line does not say that nothing was looked for and what the manager answered: {}",
        lines[0]
    );
}
