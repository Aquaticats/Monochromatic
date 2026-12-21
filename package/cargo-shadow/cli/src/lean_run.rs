//! What:
//! `cargo-shadow lean run`:
//! the one pass of the lean-folder tools over this machine,
//! cheapest mechanism first and the units pass last
//! (run records,
//! toolchains,
//! Podman,
//! idle trees,
//! older-compiler sweep and size caps).
//! Why:
//! The owner decided (2026-11-07) that the tools' first run,
//! under their own locks,
//! cleans what exists today,
//! and that a systemd user unit runs them;
//! since 2026-11-11 that unit is a continuous service,
//! one pass after another with a pause between them.
//! One deadline covers the whole run,
//! so the order is what decides which mechanism a deadline cuts:
//! measured in the first run (2026-11-07T23:52:28-05:00 to 2026-11-08T01:24:39-05:00),
//! records and toolchains took 2.5 minutes together,
//! the Podman pass 20.5 minutes,
//! the idle-trees pass 29 minutes,
//! and the units pass was stopped 40 minutes in after about 700 of several thousand profile directories.
//! In the plan's order that pass came second and starved the Podman pass.
//! The run never starts `cargo`,
//! never starts itself,
//! and obeys one deadline;
//! each mechanism prints one line per removal with its proof on standard error,
//! and the summary on standard output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runLean(options: RunOptions): number
//! ```
//!
//! The run's parts are one file each:
//! the mechanisms,
//! what the caller asked for and the order (`mechanisms_and_options.rs`),
//! what a mechanism reports and what it is given (`report_and_context.rs`),
//! the dispatch of one mechanism (`mechanism_dispatch.rs`),
//! the profile directories the units pass walks (`unit_profile_listing.rs`),
//! and the dated nightlies no checkout pins (`retired_toolchains.rs`).

/// The toolchain names the checkouts pin,
/// and the pin files that could not be read.
use crate::lean_rustup_toolchains::Pins;
/// The borrowed and owned path types the note and the recorded positions are made of.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the names this file uses from `crate::lean_checkouts`.
use crate::lean_checkouts::list_checkouts;
/// Imports the names this file uses from `crate::lean_guard`.
use crate::lean_guard::GuardEnvironment;
/// Imports the names this file uses from `crate::lean_identity`.
use crate::lean_identity::Deadline;
/// Imports the names this file uses from `crate::lean_keyed_folder`.
use crate::lean_keyed_folder::configured_base;
/// Imports the names this file uses from `crate::lean_policy`.
use crate::lean_policy::GRACE_SECONDS;
/// Imports the names this file uses from `crate::lean_progress`.
use crate::lean_progress::{
    Progress,
    state_directory,
};
/// Imports the names this file uses from `crate::lean_run_report`.
use crate::lean_run_report::{
    Place,
    measure_places,
    space_lines,
};

/// The dispatch of one mechanism of a run.
mod mechanism_dispatch;
/// The mechanisms a run takes,
/// what the caller asked for and the order they are taken in.
mod mechanisms_and_options;
/// The run-record retention step,
/// in a file of its own because `lean_run_steps.rs` has no code line left (`rust/max-lines`,
/// 300).
pub(crate) mod record_step;
/// What one mechanism reports and what the run hands it.
mod report_and_context;
/// The dated nightlies whose folders exist and that no checkout pins.
mod retired_toolchains;
/// The toolchain step,
/// in a file of its own because `lean_run_steps.rs` has no code line left (`rust/max-lines`,
/// 300).
pub(crate) mod toolchain_step;
/// What:
/// `pub(crate) mod tree_spellings;` declares the comparison of two spellings of one tree.
/// Why:
/// `--why-tree` answers for a tree by any spelling,
/// and the comparison is a subject of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as treeSpellings from './tree_spellings.ts'
/// ```
pub(crate) mod tree_spellings;
/// What:
/// `mod unit_profile_listing;` declares the profile directories the units pass walks.
/// Why:
/// Both the sweep and the size caps read the same directories with the same caps,
/// and two runs must walk them in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as unitProfileListing from './unit_profile_listing.ts'
/// ```
pub(crate) mod unit_profile_listing;

/// Re-exports the dispatch of one mechanism.
pub(crate) use self::mechanism_dispatch::run_mechanism;
/// Re-exports the mechanisms,
/// what the caller asked for and the order they are taken in.
pub use self::mechanisms_and_options::{
    Mechanism,
    RUN_ORDER,
    RunOptions,
    long_pass,
    run_order,
};
/// Re-exports what one mechanism of a run reports.
pub use self::report_and_context::MechanismReport;
/// Re-exports what a mechanism is given when the run reaches it.
pub(crate) use self::report_and_context::RunContext;
/// Imports the printing of each mechanism's result as that mechanism ends.
use self::report_and_context::say;
/// Re-exports the dated nightlies no checkout pins.
pub(crate) use self::retired_toolchains::{
    Retirement,
    retirement as retirement_of,
};

/// What:
/// `pub(crate) fn deadline_note(options: &RunOptions, state: Option<&Path>) -> String` is the last line of a run whose deadline
/// passed.
/// Why:
/// It is one sentence with one place to get wrong,
/// so a control can hold what it says against what the run did:
/// a run that removes records where the two long passes stopped,
/// and a dry run records no position at all (`run_lean` saves none when the run's own options say it is a dry run),
/// so its line must not offer a place the next run would start from.
/// The options are taken whole and not as a boolean beside them,
/// so a call site cannot pass a literal that says the other thing
/// (Low 7 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function deadlineNote(options: RunOptions, state: string | undefined): string
/// ```
pub(crate) fn deadline_note(
    options: &RunOptions,
    state: Option<&Path>,
) -> String {
    if options.dry_run {
        return String::from(
            "the run's deadline passed: what was not reached waits for the next run; a dry run records no position, so the next run starts where this one did",
        );
    }
    let where_it_continues: String = match state {
        Some(directory) => format!(
            ", and the idle-trees and units passes record where they stopped in {}",
            directory
                .join(crate::lean_progress::PROGRESS_FILE_NAME)
                .display()
        ),
        None => String::new(),
    };
    return format!(
        "the run's deadline passed: what was not reached waits for the next run{where_it_continues}"
    );
}

/// What:
/// `pub fn run_lean(options: &RunOptions) -> i32` runs the selected mechanisms in `RUN_ORDER` and prints the summary.
/// Why:
/// The exit code is 0 when the run completed (skips and kept items are not failures),
/// and 1 when no checkout could be found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runLean(options: RunOptions): number
/// ```
pub fn run_lean(options: &RunOptions) -> i32 {
    let deadline: Deadline = Deadline::after(options.deadline);
    let environment: GuardEnvironment = GuardEnvironment::real();
    let checkouts: Vec<PathBuf> = list_checkouts(&options.start);
    if checkouts.is_empty() {
        eprintln!(
            "cargo-shadow: lean run: {} is not inside a Git checkout, so no checkout was found; start it from the repository",
            options.start.display()
        );
        return 1;
    }
    let home: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let cargo_home: PathBuf = match std::env::var_os("CARGO_HOME") {
        Some(chosen) => PathBuf::from(chosen),
        None => home.join(".cargo"),
    };
    let rustup_home: PathBuf = match std::env::var_os("RUSTUP_HOME") {
        Some(chosen) => PathBuf::from(chosen),
        None => home.join(".rustup"),
    };
    let base: Option<PathBuf> = configured_base(&cargo_home);
    let mut places: Vec<(String, PathBuf)> = vec![
        (String::from("/"), PathBuf::from("/")),
        (String::from("home"), home.clone()),
    ];
    if let Some(found) = &base {
        places.push((String::from("host build base"), found.clone()));
    }
    let measured: Vec<Place> = measure_places(&places);
    let mut summary: Vec<String> = Vec::new();
    say(
        &mut summary,
        vec![format!(
            "lean run: {} checkouts, {}",
            checkouts.len(),
            if options.dry_run {
                "dry run (nothing is removed)"
            } else {
                "removing"
            }
        )],
    );
    let mut progress: Progress = Progress::default();
    let state: Option<PathBuf> = state_directory();
    match &state {
        Some(directory) => {
            let (recorded, notes) = crate::lean_progress::read(directory);
            progress = recorded;
            say(&mut summary, notes);
        }
        None => say(
            &mut summary,
            vec![String::from(
                "lean progress: neither XDG_STATE_HOME nor HOME names a state directory, so every pass starts at the front",
            )],
        ),
    }
    // What: `remember_for_pass(state.as_deref(), options.dry_run)` adds the mount points this pass sees to the record of the ones a pass
    // has seen, and `reading_notes()` says which of the three files the rule reads could not be read.
    // Why: the record is the only witness a file system that no register names leaves, so the pass keeps it before any mechanism
    // decides anything, and a file it could not read is a silence a reader must not take for a finding
    // (Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.26`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // say(summary, rememberWhatIsMounted(state)); say(summary, readingNotes());
    // ```
    say(
        &mut summary,
        crate::lean_mounts::remember_for_pass(state.as_deref(), options.dry_run),
    );
    say(&mut summary, crate::lean_mounts::reading_notes());
    // What: `crate::lean_clock::lines()` says the one thing that makes this pass weigh ages against an earlier clock, and nothing on a
    // pass the two clocks agree about.
    // Why: the step is read once here, before any mechanism, so every mechanism weighs the same clock and a person is told which
    // clock that was before the counts that rest on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // say(summary, leanClock.lines());
    // ```
    say(&mut summary, crate::lean_clock::lines());
    // What: `order` is the selected mechanisms in the order this run takes them.
    // Why: only the trees and toolchains passes consult pins, so the order decides whether the pin files are read at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = runOrder(options.only)
    // ```
    let order: Vec<Mechanism> = run_order(&options.only);
    // What: `pinned` and `blocked` are the pin set and the folders that blocked pin checks, read before any mechanism runs.
    // Why: the trees pass and the toolchains pass ask the same set, and reading it before either runs keeps one answer for both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [pinned, blocked] = pinsForRun(order, checkouts, join(rustupHome, 'settings.toml'), base, fallbackSettingsPath(), deadline)
    // ```
    let (pinned, blocked): (Pins, Vec<String>) = pins_for_run(
        &order,
        &checkouts,
        &rustup_home.join("settings.toml"),
        base.as_deref(),
        &crate::lean_rustup_toolchains::fallback_settings_path(),
        &deadline,
    );
    // What: report the shared mount observations once for the mechanisms that consult pins.
    // Why: selecting both trees and toolchains must not repeat a potentially long list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (orderUsesPins(order)) say(summary, blocked)
    // ```
    if order_uses_pins(&order) {
        say(&mut summary, blocked);
    }
    for mechanism in order {
        let context: RunContext = RunContext {
            options,
            deadline,
            environment: &environment,
            checkouts: &checkouts,
            pinned: &pinned,
            base: base.as_deref(),
            cargo_home: &cargo_home,
            rustup_home: &rustup_home,
            progress: &progress,
        };
        let report: MechanismReport = run_mechanism(mechanism, &context);
        say(&mut summary, report.lines);
        // A dry run removes nothing and reaches nothing new, so it never moves the recorded position.
        if let (Some(directory), Some(pass), false) =
            (state.as_deref(), long_pass(mechanism), options.dry_run)
        {
            progress.set(pass, report.resume_after);
            match progress.save(directory) {
                Ok(()) => {}
                Err(reason) => say(
                    &mut summary,
                    vec![format!(
                        "lean progress: could not record where this run stopped: {reason}"
                    )],
                ),
            }
        }
    }
    say(&mut summary, space_lines(&measured));
    if deadline.passed() {
        say(&mut summary, vec![deadline_note(options, state.as_deref())]);
    }
    return 0;
}

/// What:
/// `fn order_uses_pins(order: &[Mechanism]) -> bool` says whether any selected mechanism consults the pin set.
/// Why:
/// The records,
/// Podman and units mechanisms do not,
/// so a run that selects only those keeps no pin read before them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orderUsesPins = (order: Mechanism[]): boolean => order.includes('toolchains') || order.includes('trees');
/// ```
fn order_uses_pins(order: &[Mechanism]) -> bool {
    for mechanism in order {
        if matches!(mechanism, Mechanism::Toolchains | Mechanism::Trees) {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn pins_for_run(order, checkouts, settings, base, fallback_settings, deadline) -> (Pins, Vec<String>)` reads the pin set and the folders that blocked checks for a run.
/// Why:
/// Every run that consults pins reads them once,
/// and a run that consults no pins reads no pin file and names no blocked folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsForRun(order: Mechanism[], checkouts: string[], settings: string, base: string | undefined, fallback: string, deadline: Deadline): [Pins, string[]]
/// ```
fn pins_for_run(
    order: &[Mechanism],
    checkouts: &[PathBuf],
    settings: &Path,
    base: Option<&Path>,
    fallback_settings: &Path,
    deadline: &Deadline,
) -> (Pins, Vec<String>) {
    if !order_uses_pins(order) {
        return (
            Pins::from_names(&std::collections::HashSet::new()),
            Vec::new(),
        );
    }
    return crate::lean_rustup_toolchains::pins_and_blocked_folders(
        checkouts,
        settings,
        base,
        fallback_settings,
        Some(deadline),
    );
}

/// What:
/// `pub fn grace_note() -> String` names the grace period in days for the help text.
/// Why:
/// The help says exactly what the run keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const graceNote = (): string => `${GRACE_SECONDS / 86400} days`;
/// ```
pub fn grace_note() -> String {
    return format!("{} days", GRACE_SECONDS / 86_400);
}

/// The tests of the order a run takes its mechanisms in.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_run_tests.rs"]
mod lean_run_tests;

/// The checkout and shared profile listing controls.
#[cfg(test)]
#[path = "lean_run_checkout_profile_tests.rs"]
mod lean_run_checkout_profile_tests;
