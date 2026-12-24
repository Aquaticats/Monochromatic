//! What:
//! `cargo-shadow lean run`:
//! the one pass of the lean-folder tools over this machine,
//! the whole-folder step first and the long pass last
//! (build folders,
//! Podman,
//! run records,
//! toolchains,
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
//! and the units pass was stopped 40 minutes in after about 700 of several thousand profile directories.
//! The whole-folder step runs first now because the owner's rule of 2026-12-23 makes it the fastest way to free room on a full drive;
//! Podman follows it,
//! and the pin read the toolchain step consults happens only when it is reached,
//! so no long preparation keeps the earlier steps from running.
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
//! and the toolchain step.

/// The toolchain names the checkouts pin,
/// and the pin files that could not be read.
use crate::lean_rustup_toolchains::Pins;
/// The borrowed and owned path types the note and the recorded positions are made of.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the names this file uses from `crate::lean_checkouts`.
use crate::lean_checkouts::{
    common_git_directory,
    list_checkouts,
};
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
/// The toolchain step,
/// in a file of its own because `lean_run_steps.rs` has no code line left (`rust/max-lines`,
/// 300).
pub(crate) mod toolchain_step;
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

/// What:
/// `pub(crate) fn deadline_note(options: &RunOptions, state: Option<&Path>) -> String` is the last line of a run whose deadline
/// passed.
/// Why:
/// It is one sentence with one place to get wrong,
/// so a control can hold what it says against what the run did:
/// a run that removes records where the long pass stopped,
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
            ", and the units pass records where it stopped in {}",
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
/// `fn no_checkout(start: &Path) -> i32` says that no checkout was found and answers the exit code of that.
/// Why:
/// The run says it in two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noCheckout(start: string): number
/// ```
fn no_checkout(start: &Path) -> i32 {
    eprintln!(
        "cargo-shadow: lean run: {} is not inside a Git checkout, so no checkout was found; start it from the repository",
        start.display()
    );
    return 1;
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
    // What: `is_none()` asks whether there is no shared Git directory.
    // Why: a run started outside a repository ends before it writes its mount record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (commonGitDirectory(options.start) === undefined) return noCheckout(options.start)
    // ```
    if common_git_directory(&options.start).is_none() {
        return no_checkout(&options.start);
    }
    let state: Option<PathBuf> = state_directory();
    // What: `(mounts, record_lines)` takes apart the pair the step answers: the mounts to judge by, and its lines to print.
    // `as_deref` turns an owned path or nothing into a borrowed one.
    // Why: the record is corrected before the first path is judged, and every judgement of the run is by what was read after that,
    // so a line this run forgets holds nothing in this run (issue 7267).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mounts, recordLines] = correctTheRecordAndReadTheMounts(state, options.dryRun)
    // ```
    let (mounts, record_lines) = crate::lean_mounts::correct_the_record_and_read_the_mounts(
        state.as_deref(),
        options.dry_run,
    );
    let checkouts: Vec<PathBuf> = list_checkouts(&options.start, mounts);
    if checkouts.is_empty() {
        return no_checkout(&options.start);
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
    // What: the lines the correction of the mount record left, then `reading_notes()`, which says which of the three files the rule
    // reads could not be read.
    // Why: a file that could not be read is a silence a reader must not take for a finding
    // (Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.26`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // say(summary, recordLines); say(summary, mounts.readingNotes());
    // ```
    say(&mut summary, record_lines);
    say(&mut summary, mounts.reading_notes());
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
    // Why: only the short mechanisms come before the long passes, so the order decides what a deadline cuts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = runOrder(options.only)
    // ```
    let order: Vec<Mechanism> = run_order(&options.only);
    // What: `fallback_settings` is the rustup settings file the pin read falls back to.
    // Why: the pin read is lazy, so its settings path is kept here until the first pin-consulting mechanism is reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallbackSettings = fallbackSettingsPath()
    // ```
    let fallback_settings: PathBuf = crate::lean_rustup_toolchains::fallback_settings_path();
    // What: `steps` is the real pin reader and mechanism dispatcher handed to the walk.
    // Why: the walk takes one object with those two methods, so a control can hand it stand-ins through the same order and progress record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = new RealMechanismSteps(order, options, environment, checkouts, base, cargoHome, rustupHome, fallbackSettings)
    // ```
    let background: crate::lean_build_folders::BackgroundRemovals =
        crate::lean_build_folders::BackgroundRemovals::new();
    let mut steps: RealMechanismSteps = RealMechanismSteps {
        order: &order,
        options,
        environment: &environment,
        checkouts: &checkouts,
        base: base.as_deref(),
        rustup_home: &rustup_home,
        fallback_settings: &fallback_settings,
        background: &background,
    };
    // What: `run_mechanisms` walks `order` with the pin read and the step behind `steps`.
    // Why: it is the one walk that applies the order, reads pins lazily and records where a long pass stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runMechanisms(order, options, deadline, state, progress, summary, steps)
    // ```
    run_mechanisms(
        &order,
        options,
        &deadline,
        state.as_deref(),
        &mut progress,
        &mut summary,
        &mut steps,
    );
    for result in background.finish() {
        say(
            &mut summary,
            crate::lean_run_folders::collection_lines(&result.collection, false),
        );
    }
    say(&mut summary, space_lines(&measured));
    if deadline.passed() {
        say(&mut summary, vec![deadline_note(options, state.as_deref())]);
    }
    return 0;
}

/// What:
/// `trait MechanismSteps` is the two actions a run's walk asks of its steps:
/// read the pin set and run one mechanism.
/// Why:
/// The real run and a control's stand-ins differ in those two actions only,
/// so the walk can take either without a closure that captures the run's state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MechanismSteps { readPins(deadline: Deadline): [Pins, string[]]; runStep(mechanism: Mechanism, deadline: Deadline, progress: Progress, pinned: Pins): MechanismReport }
/// ```
trait MechanismSteps {
    /// What:
    /// `read_pins` reads the pin set and the blocked-folder report for this run.
    /// Why:
    /// Only the toolchain pass needs it,
    /// and it is called just before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(deadline: Deadline): [Pins, string[]]
    /// ```
    fn read_pins(
        &mut self,
        deadline: &Deadline,
    ) -> (Pins, Vec<String>);

    /// What:
    /// `run_step` runs one mechanism and answers its report.
    /// Why:
    /// The walk prints the report's lines and records its resume position after a long pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism: Mechanism, deadline: Deadline, progress: Progress, pinned: Pins): MechanismReport
    /// ```
    fn run_step(
        &mut self,
        mechanism: Mechanism,
        deadline: &Deadline,
        progress: &Progress,
        pinned: &Pins,
    ) -> MechanismReport;
}

/// What:
/// `struct RealMechanismSteps<'a>` is the real pin reader and mechanism dispatcher a run hands its walk.
/// Why:
/// It holds the run's borrowed facts for the walk without a closure that captures them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealMechanismSteps { constructor(readonly order, readonly options, readonly environment, readonly checkouts, readonly base, readonly cargoHome, readonly rustupHome, readonly fallbackSettings) {} }
/// ```
struct RealMechanismSteps<'a> {
    /// The selected mechanisms in the order the walk takes them.
    order: &'a [Mechanism],
    /// What the caller asked the run for.
    options: &'a RunOptions,
    /// The process table the guards read.
    environment: &'a GuardEnvironment,
    /// The checkouts the run found.
    checkouts: &'a [PathBuf],
    /// The host build base when the Cargo configuration has one.
    base: Option<&'a Path>,
    /// The rustup home the toolchains and settings live under.
    rustup_home: &'a Path,
    /// The rustup settings file the pin read falls back to.
    fallback_settings: &'a Path,
    /// The background removal jobs this run joins at its end.
    background: &'a crate::lean_build_folders::BackgroundRemovals,
}

/// The real steps a run hands its walk.
impl MechanismSteps for RealMechanismSteps<'_> {
    /// What:
    /// `read_pins` reads the shared pin set and blocked-folder report once for this run.
    /// Why:
    /// The toolchain pass asks the set,
    /// and the walk calls this just before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(deadline: Deadline): [Pins, string[]] { return pinsForRun(this.order, this.checkouts, join(this.rustupHome, 'settings.toml'), this.base, this.fallbackSettings, deadline) }
    /// ```
    fn read_pins(
        &mut self,
        deadline: &Deadline,
    ) -> (Pins, Vec<String>) {
        return pins_for_run(
            self.order,
            self.checkouts,
            &self.rustup_home.join("settings.toml"),
            self.base,
            self.fallback_settings,
            deadline,
        );
    }

    /// What:
    /// `run_step` builds the mechanism's context and calls the production dispatcher.
    /// Why:
    /// This is the real run's one place that turns the walk's arguments into a mechanism report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism, deadline, progress, pinned): MechanismReport { return runMechanism(mechanism, new RunContext(...)) }
    /// ```
    fn run_step(
        &mut self,
        mechanism: Mechanism,
        deadline: &Deadline,
        progress: &Progress,
        pinned: &Pins,
    ) -> MechanismReport {
        // What: `context` is what one mechanism is given when the run reaches it.
        // Why: the dispatcher reads the run's options, deadline, environment, checkouts, pin set and base from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = new RunContext(this.options, deadline, this.environment, this.checkouts, pinned, this.base, this.cargoHome, this.rustupHome, progress)
        // ```
        let context: RunContext = RunContext {
            options: self.options,
            deadline: *deadline,
            environment: self.environment,
            checkouts: self.checkouts,
            pinned,
            base: self.base,
            rustup_home: self.rustup_home,
            progress,
            background: self.background,
        };
        return run_mechanism(mechanism, &context);
    }
}

/// What:
/// `fn run_mechanisms(...)` walks the selected mechanisms in order,
/// reads pins lazily,
/// and records where a long pass stopped.
/// Why:
/// The walk is the one place the run's order is applied,
/// and taking a `MechanismSteps` lets a control run stand-ins through the same order and progress record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMechanisms(order: Mechanism[], options: RunOptions, deadline: Deadline, state: string | undefined, progress: Progress, summary: string[], steps: MechanismSteps): void
/// ```
fn run_mechanisms<S>(
    order: &[Mechanism],
    options: &RunOptions,
    deadline: &Deadline,
    state: Option<&Path>,
    progress: &mut Progress,
    summary: &mut Vec<String>,
    steps: &mut S,
) where
    S: MechanismSteps,
{
    // What: `pinned` is the pin set every pin-consulting mechanism receives, empty until the first pin read.
    // Why: records and Podman consult no pins, so no pin file is read before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pinned: Pins = new Pins(new Set())
    // ```
    let mut pinned: Pins = Pins::from_names(&std::collections::HashSet::new());
    // What: `pins_read` says whether `read_pins` has run for this pass.
    // Why: the toolchain pass is the only pin-consulting mechanism, so reading it once keeps one answer for that pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pinsRead: boolean = false
    // ```
    let mut pins_read: bool = false;
    for mechanism in order {
        // What: `mechanism_uses_pins(*mechanism)` asks whether this mechanism consults the pin set.
        // Why: the pin read happens just before the first mechanism that needs it, never before the short mechanisms that do not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mechanismUsesPins(mechanism) && !pinsRead) { ... }
        // ```
        if mechanism_uses_pins(*mechanism) && !pins_read {
            // What: `(found, lines)` is the pin set and the blocked-folder report from one pin read.
            // Why: the read is at this point of the walk, after every short mechanism that came before it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [found, lines] = readPins(deadline)
            // ```
            let (found, lines): (Pins, Vec<String>) = steps.read_pins(deadline);
            pinned = found;
            pins_read = true;
            say(summary, lines);
        }
        // What: `report` is what this mechanism did given the deadline, current progress and pin set.
        // Why: the next mechanism and the progress record read its answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = runStep(mechanism, deadline, progress, pinned)
        // ```
        let report: MechanismReport = steps.run_step(*mechanism, deadline, &*progress, &pinned);
        say(summary, report.lines);
        // What: a non-dry run records the position of a long pass after its step returns.
        // Why: a pass the deadline cut continues where it stopped, and a dry run records no position at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state && longPass(mechanism) && !options.dryRun) { progress.set(pass, report.resumeAfter); progress.save(state) }
        // ```
        if let (Some(directory), Some(pass), false) =
            (state, long_pass(*mechanism), options.dry_run)
        {
            progress.set(pass, report.resume_after);
            match progress.save(directory) {
                Ok(()) => {}
                Err(reason) => say(
                    summary,
                    vec![format!(
                        "lean progress: could not record where this run stopped: {reason}"
                    )],
                ),
            }
        }
    }
}

/// What:
/// `fn mechanism_uses_pins(mechanism: Mechanism) -> bool` says whether a mechanism consults the pin set.
/// Why:
/// The pin read is delayed until the first mechanism that needs it,
/// so records and Podman never wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mechanismUsesPins = (mechanism: Mechanism): boolean => mechanism === 'toolchains';
/// ```
fn mechanism_uses_pins(mechanism: Mechanism) -> bool {
    return matches!(mechanism, Mechanism::Toolchains);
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
/// const orderUsesPins = (order: Mechanism[]): boolean => order.includes('toolchains');
/// ```
fn order_uses_pins(order: &[Mechanism]) -> bool {
    for mechanism in order {
        if mechanism_uses_pins(*mechanism) {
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
