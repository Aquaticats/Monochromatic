//! The order a lean run takes its mechanisms in:
//! the whole-folder step first,
//! the other short ones next,
//! and the units pass last,
//! so a run that reaches its deadline cuts the pass that can afford to wait instead of the passes behind it.

use std::{
    collections::HashSet,
    fs,
    fs::File,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
    process::Command,
    time::Duration,
};

use clap::ValueEnum;
use rustix::fs::{
    FlockOperation,
    flock,
};

use crate::cli::MechanismName;
use crate::lean_command::mechanism_of;
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::{
    Deadline,
    now_seconds,
};
use crate::lean_progress::{
    LongPass,
    Progress,
};
use crate::lean_run::{
    Mechanism,
    MechanismReport,
    RUN_ORDER,
    RunContext,
    RunOptions,
    long_pass,
    run_mechanism,
    run_order,
};
use crate::lean_rustup_toolchains::Pins;
use crate::lean_test_support::{
    BUILD_LOCK,
    DAY,
    a_deadline_that_does_not_pass,
    age_everything,
    make_tree,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

#[test]
fn a_run_starts_with_the_short_mechanisms_and_ends_with_the_units_pass() {
    assert_eq!(
        run_order(&[]),
        vec![
            Mechanism::Trees,
            Mechanism::Podman,
            Mechanism::PauseProcesses,
            Mechanism::Records,
            Mechanism::Toolchains,
            Mechanism::Units
        ]
    );
}

/// What:
/// `fn stand_in_pins() -> (Pins, Vec<String>)` is the empty pin set a control's stand-in walk hands its steps.
/// Why:
/// A control of the order and progress record judges its own stand-ins and reads no pin file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInPins = (): [Pins, string[]] => [new Pins(new Set()), []]
/// ```
fn stand_in_pins() -> (Pins, Vec<String>) {
    // What: the empty pin set and no blocked folder report.
    // Why: a control whose stand-ins are its subject has no checkout to read pins from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [new Pins(new Set()), []]
    // ```
    return (Pins::from_names(&HashSet::new()), Vec::new());
}

/// What:
/// `struct OutlastingUnitsSteps` is a stand-in walk whose `units` step holds past the deadline.
/// Why:
/// It exercises the production order without reading a checkout or removing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OutlastingUnitsSteps { started: Mechanism[] = []; podmanBeforeDeadline = false }
/// ```
#[derive(Default)]
struct OutlastingUnitsSteps {
    /// The mechanisms the walk reached,
    /// in order.
    started: Vec<Mechanism>,
    /// Whether Podman was reached before the deadline passed.
    podman_before_deadline: bool,
}

/// The stand-in steps of the outlasting-units control.
impl super::MechanismSteps for OutlastingUnitsSteps {
    /// What:
    /// `read_pins` answers the empty pin set without reading a file.
    /// Why:
    /// the control's subject is the order and the deadline,
    /// not pin files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(): [Pins, string[]] { return [new Pins(new Set()), []] }
    /// ```
    fn read_pins(
        &mut self,
        _deadline: &Deadline,
    ) -> (Pins, Vec<String>) {
        return stand_in_pins();
    }

    /// What:
    /// `run_step` records the step,
    /// holds past the deadline on `units`,
    /// and answers one line.
    /// Why:
    /// the walk's order and deadline must show that the long units stand-in does not keep Podman from running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism, deadline): MechanismReport { this.started.push(mechanism); if (mechanism === 'Podman') this.podmanBeforeDeadline = !deadline.passed(); if (mechanism === 'Units') await sleep(250); return { lines: [`${mechanism}: stand-in`], resumeAfter: undefined } }
    /// ```
    fn run_step(
        &mut self,
        mechanism: Mechanism,
        at: &Deadline,
        _progress: &Progress,
        _pinned: &Pins,
    ) -> MechanismReport {
        self.started.push(mechanism);
        if mechanism == Mechanism::Podman {
            self.podman_before_deadline = !at.passed();
        }
        if mechanism == Mechanism::Units {
            // What: the stand-in units step holds past the run's deadline.
            // Why: it stands for a long step that does not end before the deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(250)
            // ```
            std::thread::sleep(Duration::from_millis(250));
        }
        // What: and answers one report line of its own.
        // Why: the walk prints what every step reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { lines: [`${mechanism}: stand-in`], resumeAfter: undefined }
        // ```
        return MechanismReport {
            lines: vec![format!("{mechanism:?}: stand-in")],
            resume_after: None,
        };
    }
}

/// What:
/// `struct PinReadSteps` is a stand-in walk whose pin read holds past the deadline.
/// Why:
/// It records whether the pin read happens after every short step that consults no pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PinReadSteps { events: string[] = [] }
/// ```
#[derive(Default)]
struct PinReadSteps {
    /// The events of the walk:
    /// one `pins` event for the pin read and one mechanism name per step.
    events: Vec<String>,
}

/// The stand-in steps of the long pin-read control.
impl super::MechanismSteps for PinReadSteps {
    /// What:
    /// `read_pins` records a `pins` event and holds past the deadline.
    /// Why:
    /// it stands for the long pin preparation a full pass does on every checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(): [Pins, string[]] { this.events.push('pins'); await sleep(150); return [new Pins(new Set()), []] }
    /// ```
    fn read_pins(
        &mut self,
        _deadline: &Deadline,
    ) -> (Pins, Vec<String>) {
        self.events.push(String::from("pins"));
        // What: the pin read holds past the deadline.
        // Why: it stands for the long pin preparation a full pass does on every checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(150)
        // ```
        std::thread::sleep(Duration::from_millis(150));
        return stand_in_pins();
    }

    /// What:
    /// `run_step` records the mechanism name and answers one line.
    /// Why:
    /// the event list shows the step order around the pin read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism): MechanismReport { this.events.push(mechanism); return { lines: [`${mechanism}: stand-in`], resumeAfter: undefined } }
    /// ```
    fn run_step(
        &mut self,
        mechanism: Mechanism,
        _deadline: &Deadline,
        _progress: &Progress,
        _pinned: &Pins,
    ) -> MechanismReport {
        self.events.push(format!("{mechanism:?}"));
        return MechanismReport {
            lines: vec![format!("{mechanism:?}: stand-in")],
            resume_after: None,
        };
    }
}

/// What:
/// `struct StoppedUnitsSteps` is a stand-in units step that stops at a stated profile directory.
/// Why:
/// the first run of the resume control needs to write that position into the progress record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StoppedUnitsSteps { constructor(readonly stoppedAt: string) {} }
/// ```
struct StoppedUnitsSteps {
    /// The profile directory the stand-in stopped at.
    stopped_at: PathBuf,
}

/// The first-run stand-in steps of the resume control.
impl super::MechanismSteps for StoppedUnitsSteps {
    /// What:
    /// `read_pins` answers the empty pin set without reading a file.
    /// Why:
    /// the control runs only the units step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(): [Pins, string[]] { return [new Pins(new Set()), []] }
    /// ```
    fn read_pins(
        &mut self,
        _deadline: &Deadline,
    ) -> (Pins, Vec<String>) {
        return stand_in_pins();
    }

    /// What:
    /// `run_step` starts at the front,
    /// holds past the deadline,
    /// and answers where it stopped.
    /// Why:
    /// it stands for the long step a deadline cuts and the position it records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism, deadline, progress): MechanismReport { assert(progress.after('units') === undefined); await sleep(40); assert(deadline.passed()); return { lines: ['units: stand-in stopped'], resumeAfter: this.stoppedAt } }
    /// ```
    fn run_step(
        &mut self,
        _mechanism: Mechanism,
        at: &Deadline,
        progress: &Progress,
        _pinned: &Pins,
    ) -> MechanismReport {
        assert_eq!(
            progress.after(LongPass::Units),
            None,
            "the first run starts at the front"
        );
        // What: the stand-in units step holds past the deadline and answers where it stopped.
        // Why: it stands for the long step a deadline cuts and the position it records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(40); return { lines: ['units: stopped'], resumeAfter: stoppedAt }
        // ```
        std::thread::sleep(Duration::from_millis(40));
        assert!(at.passed());
        return MechanismReport {
            lines: vec![String::from("units: stand-in stopped")],
            resume_after: Some(self.stopped_at.clone()),
        };
    }
}

/// What:
/// `struct ResumedUnitsSteps` is a stand-in units step that records where the resumed run starts.
/// Why:
/// the control reads that position to show the resumed run continues where the first stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ResumedUnitsSteps { seenStart: string | undefined = undefined }
/// ```
#[derive(Default)]
struct ResumedUnitsSteps {
    /// The position the resumed run was handed for the units pass.
    seen_start: Option<PathBuf>,
}

/// The resumed-run stand-in steps of the resume control.
impl super::MechanismSteps for ResumedUnitsSteps {
    /// What:
    /// `read_pins` answers the empty pin set without reading a file.
    /// Why:
    /// the control runs only the units step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPins(): [Pins, string[]] { return [new Pins(new Set()), []] }
    /// ```
    fn read_pins(
        &mut self,
        _deadline: &Deadline,
    ) -> (Pins, Vec<String>) {
        return stand_in_pins();
    }

    /// What:
    /// `run_step` records the position it was handed and finishes the list.
    /// Why:
    /// a finished pass leaves no position for the next run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runStep(mechanism, deadline, progress): MechanismReport { this.seenStart = progress.after('units'); return { lines: ['units: stand-in finished'], resumeAfter: undefined } }
    /// ```
    fn run_step(
        &mut self,
        _mechanism: Mechanism,
        _deadline: &Deadline,
        progress: &Progress,
        _pinned: &Pins,
    ) -> MechanismReport {
        self.seen_start = progress.after(LongPass::Units).map(Path::to_path_buf);
        // What: the resumed stand-in finishes the remaining list and leaves no position.
        // Why: a finished pass starts at the front next time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { lines: ['units: finished'], resumeAfter: undefined }
        // ```
        return MechanismReport {
            lines: vec![String::from("units: stand-in finished")],
            resume_after: None,
        };
    }
}

/// A `units` step that outlasts the run's deadline does not keep `podman` from having run.
/// The stand-ins walk the production order and record every step the loop reaches.
#[test]
fn a_units_step_that_outlasts_the_deadline_does_not_keep_podman_from_having_run() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    // What: `options` is a whole run whose deadline is short enough for the stand-in units step to outlast it.
    // Why: the control needs the deadline to pass inside `units`, the state the issue's pass was in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { dryRun: true, only: [], deadline: 200, start: '/', whyTrees: [] }
    // ```
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: Vec::new(),
        deadline: Duration::from_millis(200),
        start: PathBuf::from("/"),
    };
    // What: `deadline` is the one deadline the walk and its stand-ins share.
    // Why: the stand-in units step waits past it, and the control reads whether Podman ran before it passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Deadline.after(options.deadline)
    // ```
    let deadline: Deadline = Deadline::after(options.deadline);
    // What: `progress` and `summary` are what the walk writes its position and lines into.
    // Why: the walk takes both as its own state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progress = new Progress(); const summary: string[] = []
    // ```
    let mut progress: Progress = Progress::default();
    let mut summary: Vec<String> = Vec::new();
    // What: `steps` is the stand-in walk that records the order and holds past the deadline in `units`.
    // Why: the walk drives it through the production order and deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = new OutlastingUnitsSteps()
    // ```
    let mut steps: OutlastingUnitsSteps = OutlastingUnitsSteps::default();
    super::run_mechanisms(
        &run_order(&options.only),
        &options,
        &deadline,
        None,
        &mut progress,
        &mut summary,
        &mut steps,
    );
    let reached: Vec<Mechanism> = steps.started;
    let podman_before_deadline: bool = steps.podman_before_deadline;
    assert_eq!(
        reached.first(),
        Some(&Mechanism::Trees),
        "the whole-folder step is the first step the run reaches: {reached:?}"
    );
    let podman_at: usize = reached
        .iter()
        .position(|mechanism| {
            return *mechanism == Mechanism::Podman;
        })
        .expect("Podman is in the reached list");
    let units_at: usize = reached
        .iter()
        .position(|mechanism| {
            return *mechanism == Mechanism::Units;
        })
        .expect("Units is in the reached list");
    assert!(
        podman_at < units_at,
        "Podman runs before the long units step: {reached:?}"
    );
    assert!(
        podman_before_deadline,
        "Podman is reached before the deadline passes: {reached:?}"
    );
    assert!(
        deadline.passed(),
        "the stand-in units step must outlast the deadline so this control reached the state it tests"
    );
}

/// A pin read that outlasts the deadline runs only where the first pin-consulting step is reached,
/// after Podman and the run records have already run.
#[test]
fn a_pin_read_that_outlasts_the_deadline_does_not_keep_podman_from_having_run() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: Vec::new(),
        deadline: Duration::from_millis(100),
        start: PathBuf::from("/"),
    };
    let deadline: Deadline = Deadline::after(options.deadline);
    let mut progress: Progress = Progress::default();
    let mut summary: Vec<String> = Vec::new();
    // What: `steps` is the stand-in walk whose pin read holds past the deadline.
    // Why: the walk records when the pin read happens relative to the short steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = new PinReadSteps()
    // ```
    let mut steps: PinReadSteps = PinReadSteps::default();
    super::run_mechanisms(
        &run_order(&options.only),
        &options,
        &deadline,
        None,
        &mut progress,
        &mut summary,
        &mut steps,
    );
    let reached: Vec<String> = steps.events;
    let at = |name: &str| -> usize {
        return reached
            .iter()
            .position(|event| {
                return event == name;
            })
            .unwrap_or_else(|| panic!("no event `{name}`: {reached:?}"));
    };
    assert!(
        at("Podman") < at("pins"),
        "the pin read waits until after Podman: {reached:?}"
    );
    assert!(
        at("Records") < at("pins"),
        "the pin read waits until after the run records: {reached:?}"
    );
    assert!(
        at("pins") < at("Toolchains"),
        "the pin read happens just before the first step that asks for it: {reached:?}"
    );
}

/// A run resumed after its deadline continues the long units step at the position the first run recorded.
#[test]
fn a_run_resumed_after_a_deadline_continues_where_the_units_step_stopped() {
    let own = crate::test_scratch::stated_state_directory::own();
    let state: PathBuf = own.directory().to_path_buf();
    // What: `stopped_at` is the profile directory the first run's stand-in units step stopped at.
    // Why: the second run's stand-in must be handed this same position from the record the first run wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stoppedAt = '/base/00/aaaa/debug'
    // ```
    let stopped_at: PathBuf = PathBuf::from("/base/00/aaaa/debug");
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Units],
        deadline: Duration::from_secs(10),
        start: PathBuf::from("/"),
    };
    let mut progress: Progress = Progress::default();
    let mut summary: Vec<String> = Vec::new();
    // What: `steps` is the first run's stand-in units step that stops at `stopped_at`.
    // Why: the first run writes that position into the progress record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = new StoppedUnitsSteps(stoppedAt)
    // ```
    let mut steps: StoppedUnitsSteps = StoppedUnitsSteps {
        stopped_at: stopped_at.clone(),
    };
    super::run_mechanisms(
        &run_order(&options.only),
        &options,
        &Deadline::after(Duration::from_millis(20)),
        Some(&state),
        &mut progress,
        &mut summary,
        &mut steps,
    );
    let (recorded, notes) = crate::lean_progress::read(&state);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(
        recorded.after(LongPass::Units),
        Some(stopped_at.as_path()),
        "the first run recorded where the units step stopped"
    );
    // What: `resumed_progress` is the position record the next run loads.
    // Why: the resumed run must continue where the first run stopped, not at the front.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resumedProgress = recorded
    // ```
    let mut resumed_progress: Progress = recorded;
    let mut resumed_summary: Vec<String> = Vec::new();
    // What: `resumed_steps` is the second run's stand-in units step that records where it was handed in.
    // Why: the control reads its `seen_start` to show the resumed run continues at the saved position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resumedSteps = new ResumedUnitsSteps()
    // ```
    let mut resumed_steps: ResumedUnitsSteps = ResumedUnitsSteps::default();
    super::run_mechanisms(
        &run_order(&options.only),
        &options,
        &Deadline::after(options.deadline),
        Some(&state),
        &mut resumed_progress,
        &mut resumed_summary,
        &mut resumed_steps,
    );
    assert_eq!(
        resumed_steps.seen_start,
        Some(stopped_at),
        "the resumed run continued after the position the first run recorded"
    );
    let (cleared, _) = crate::lean_progress::read(&state);
    assert_eq!(
        cleared.after(LongPass::Units),
        None,
        "a pass that finished the list leaves no position"
    );
}

#[test]
fn a_run_of_a_subset_keeps_that_order() {
    assert_eq!(
        run_order(&[Mechanism::Units, Mechanism::Records]),
        vec![Mechanism::Records, Mechanism::Units]
    );
}

#[test]
fn every_mechanism_the_command_line_names_is_in_the_order() {
    let named: Vec<Mechanism> = MechanismName::value_variants()
        .iter()
        .map(|name| {
            return mechanism_of(*name);
        })
        .collect();
    assert_eq!(
        named.len(),
        RUN_ORDER.len(),
        "the command line names {named:?}"
    );
    for mechanism in named {
        assert!(
            RUN_ORDER.contains(&mechanism),
            "{mechanism:?} is missing from the run order"
        );
    }
}

#[test]
fn the_two_long_passes_keep_a_position_and_the_short_mechanisms_do_not() {
    assert!(long_pass(Mechanism::Trees).is_none());
    assert!(long_pass(Mechanism::Units).is_some());
    for short in [Mechanism::Records, Mechanism::Toolchains, Mechanism::Podman] {
        assert!(long_pass(short).is_none(), "{short:?}");
    }
}

/// The units pass continues after the profile directory the last run stopped at,
/// keeps its position when the deadline cuts it before its first profile,
/// and leaves no position behind once it finishes the list.
#[test]
fn the_units_pass_continues_after_the_recorded_profile_directory() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let earlier: PathBuf = make_tree(&base, "ab/00000000000004", None);
    let later: PathBuf = make_tree(&base, "ab/00000000000005", None);
    let earlier_profile: PathBuf = earlier.join("debug");
    let later_profile: PathBuf = later.join("debug");
    for tree in [&earlier, &later] {
        age_everything(tree, now_seconds() - 30 * DAY);
    }
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Units],
        deadline: Duration::from_secs(120),
        start: root.path().to_path_buf(),
    };
    let environment: GuardEnvironment = GuardEnvironment::real();
    let pinned: Pins = Pins::from_names(&HashSet::new());
    let checkouts: Vec<PathBuf> = Vec::new();
    let background = crate::lean_build_folders::BackgroundRemovals::new();
    let run_with = |after: Option<PathBuf>, deadline: Duration| -> MechanismReport {
        let mut progress: Progress = Progress::default();
        progress.set(LongPass::Units, after);
        let context = RunContext {
            options: &options,
            deadline: Deadline::after(deadline),
            environment: &environment,
            checkouts: &checkouts,
            pinned: &pinned,
            base: Some(&base),
            rustup_home: root.path(),
            progress: &progress,
            background: &background,
        };
        return run_mechanism(Mechanism::Units, &context);
    };
    // The deadline is already gone, so even the listing of the profile directories is cut: nothing is judged and the position it
    // started at is kept.
    // What: the cut names the listing rather than a count of judged directories.
    // Why: the listing reads every tree and every target directory, which is itself longer than a bound, so a pass with no time left
    // has not reached a profile directory at all and says which read ended it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(cut.lines.some((line) => line.includes('the deadline passed while listing the profile directories, so no profile directory was judged')));
    // ```
    let cut: MechanismReport = run_with(Some(earlier_profile.clone()), Duration::from_secs(0));
    assert!(
        cut.lines.iter().any(|line| {
            return line
                .contains("the deadline passed while listing the profile directories, so no profile directory was judged");
        }),
        "{:?}",
        cut.lines
    );
    // What: the position the pass started at is the one it answers with, so the next run resumes there.
    // Why: a listing the deadline cut judges nothing and reaches no place of its own, so the record must not move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(cut.resumeAfter === earlierProfile);
    // ```
    assert_eq!(
        cut.resume_after,
        Some(earlier_profile),
        "a pass cut before its first profile keeps the position it started at"
    );
    // The record already names the last profile, so there is nothing left and the next run starts at the front.
    let exhausted: MechanismReport = run_with(Some(later_profile), Duration::from_secs(120));
    assert!(
        exhausted.lines.iter().any(|line| {
            return line.contains("0 of 0 profile directories read");
        }),
        "{:?}",
        exhausted.lines
    );
    assert_eq!(exhausted.resume_after, None);
    // No record: the whole list, and no position left behind.
    let whole: MechanismReport = run_with(None, Duration::from_secs(120));
    assert!(
        whole.lines.iter().any(|line| {
            return line.contains("2 of 2 profile directories read");
        }),
        "{:?}",
        whole.lines
    );
    assert_eq!(
        whole.resume_after, None,
        "the pass finished the list it was given"
    );
}

/// A run that selects no mechanism consulting pins reads no pin file.
/// The malformed lock is the positive control that a scan which runs names it as unread.
#[test]
fn a_run_whose_mechanisms_do_not_use_pins_reads_none_of_them() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    let lock: PathBuf = checkout.join(crate::constants::TOOLCHAIN_LOCK_NAME);
    fs::write(&lock, "{").expect("malformed lock");
    let settings: PathBuf = root.path().join("settings.toml");
    let fallback: PathBuf = root.path().join("fallback.toml");
    let deadline: Deadline = Deadline::after(Duration::from_secs(60));
    for mechanism in [
        Mechanism::Trees,
        Mechanism::Records,
        Mechanism::Podman,
        Mechanism::Units,
    ] {
        let (pins, blocked): (Pins, Vec<String>) = super::pins_for_run(
            &[mechanism],
            std::slice::from_ref(&checkout),
            &settings,
            None,
            &fallback,
            &deadline,
            true,
        );
        assert!(
            pins.files_not_read.is_empty() && pins.unread_reason().is_none() && blocked.is_empty(),
            "{mechanism:?} read pin files: {:?} {blocked:?}",
            pins.files_not_read
        );
    }
    for mechanism in [Mechanism::Toolchains] {
        let (pins, _): (Pins, Vec<String>) = super::pins_for_run(
            &[mechanism],
            std::slice::from_ref(&checkout),
            &settings,
            None,
            &fallback,
            &deadline,
            true,
        );
        assert!(
            pins.unread_reason().is_some(),
            "{mechanism:?} did not read the malformed lock: {:?}",
            pins.names
        );
    }
}

/// A pin scan whose deadline has passed stops before reading a pin file and marks its evidence incomplete.
/// The same fixture with time left reads the malformed lock and names it.
#[test]
fn pins_and_blocked_folders_stops_at_a_deadline_and_keeps_every_pin_incomplete() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    let lock: PathBuf = checkout.join(crate::constants::TOOLCHAIN_LOCK_NAME);
    fs::write(&lock, "{").expect("malformed lock");
    let settings: PathBuf = root.path().join("settings.toml");
    let fallback: PathBuf = root.path().join("fallback.toml");
    let (stopped, _): (Pins, Vec<String>) = crate::lean_rustup_toolchains::pins_and_blocked_folders(
        std::slice::from_ref(&checkout),
        &settings,
        None,
        &fallback,
        Some(&Deadline::after(Duration::from_secs(0))),
        true,
    );
    let why: String = stopped
        .unread_reason()
        .expect("a scan cut by the deadline keeps every dated nightly");
    assert!(why.contains("deadline passed"), "{why}");
    assert!(
        !stopped
            .files_not_read
            .iter()
            .any(|line| return line.contains(&lock.display().to_string())),
        "a scan past its deadline read a pin file: {:?}",
        stopped.files_not_read
    );
    let (complete, _): (Pins, Vec<String>) =
        crate::lean_rustup_toolchains::pins_and_blocked_folders(
            &[checkout],
            &settings,
            None,
            &fallback,
            Some(&Deadline::after(Duration::from_secs(60))),
            true,
        );
    let read_why: String = complete
        .unread_reason()
        .expect("the malformed lock is read when time is left");
    assert!(read_why.contains(&lock.display().to_string()), "{read_why}");
    assert!(!read_why.contains("deadline passed"), "{read_why}");
}

//region Controls of what the build-folder step prints and lists, restored against the whole-folder step

/// What:
/// `fn a_pass_over(base: &Path, dry_run: bool) -> Vec<String>` runs the build-folder step over a fixture base
/// Why:
/// Every control here reads what a person would read:
/// the early lines and the final lines of the joined job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPassOver = (base: string, dryRun: boolean): string[] => [...folderReport(base).lines, ...join()]
/// ```
fn a_pass_over(
    base: &Path,
    dry_run: bool,
) -> Vec<String> {
    let options: RunOptions = RunOptions {
        dry_run,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: base.to_path_buf(),
    };
    let background: crate::lean_build_folders::BackgroundRemovals =
        crate::lean_build_folders::BackgroundRemovals::new();
    // What: the clock is two days ahead of the real one.
    // Why: a fixture's status-change time is the moment it was written, and no call dates it back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = nowSeconds() + 2 * DAY
    // ```
    let now: i64 = now_seconds() + 2 * DAY;
    let mut lines: Vec<String> = crate::lean_run_folders::folder_report(
        base,
        &options,
        &Deadline::after(options.deadline),
        &GuardEnvironment::real(),
        &background,
        now,
        None,
    )
    .lines;
    for result in background.finish() {
        lines.extend(crate::lean_run_folders::collection_lines(
            &result.collection,
            false,
        ));
    }
    return lines;
}

/// What:
/// `fn said(lines: &[String], words: &str) -> bool` says whether some line holds the words.
/// Why:
/// The controls ask the same question of many reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = (lines: string[], words: string) => lines.some((line) => line.includes(words))
/// ```
fn said(
    lines: &[String],
    words: &str,
) -> bool {
    // What: `.iter().any(|line| ...)` is true when the closure answers true for one line.
    // Why: the words may stand in any line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.some((line) => line.includes(words))
    // ```
    return lines.iter().any(|line| return line.contains(words));
}

#[test]
fn a_dry_run_counts_the_kept_folders_by_reason_and_says_would_remove() {
    // A dry run reads the records of which workspace a folder belongs to, so this process states that it has none.
    crate::test_scratch::stated_state_directory::none();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let old: PathBuf = make_tree(&base, "ab/00000000000001", None);
    let young: PathBuf = make_tree(&base, "ab/00000000000002", None);
    age_everything(&old, now_seconds() - 30 * DAY);
    age_everything(&young, now_seconds() + 2 * DAY - 60);
    let lines: Vec<String> = a_pass_over(&base, true);
    assert!(said(&lines, "would remove 1 ("), "{lines:?}");
    assert!(
        said(
            &lines,
            "kept by reason: 1 built within a day while there is room"
        ) || said(&lines, "free room below the bound"),
        "{lines:?}"
    );
    assert!(old.exists() && young.exists(), "a dry run removes nothing");
}

#[test]
fn a_pass_counts_every_cause_a_fixture_can_keep_a_folder_for() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let within: PathBuf = make_tree(&base, "ab/00000000000021", None);
    let held: PathBuf = make_tree(&base, "ab/00000000000022", None);
    let used: PathBuf = make_tree(&base, "ab/00000000000023", None);
    let unread: PathBuf = make_tree(&base, "ab/00000000000024", None);
    let gone: PathBuf = make_tree(&base, "ab/00000000000025", None);
    let other: PathBuf = make_tree(&base, "ab/00000000000026", None);
    let now: i64 = now_seconds() + 2 * DAY;
    age_everything(&within, now - 60);
    let lock: File = File::open(held.join("debug").join(BUILD_LOCK)).expect("lock file");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let mut child = Command::new("sleep")
        .arg("120")
        .current_dir(used.join("debug"))
        .spawn()
        .expect("start sleep");
    fs::remove_file(other.join("debug").join(BUILD_LOCK)).expect("remove the lock file");
    fs::create_dir(other.join("debug").join(BUILD_LOCK)).expect("a folder at the lock's name");
    let trees = crate::lean_build_trees::list_trees(&base, &a_deadline_that_does_not_pass())
        .expect("a fixture base is listed whole");
    fs::remove_dir_all(&gone).expect("gone before it is judged");
    fs::set_permissions(&unread, fs::Permissions::from_mode(0o000)).expect("mode");
    if fs::read_dir(&unread).is_ok() {
        skip_or_fail(
            "this account may list a folder of mode 0o000, so it cannot be shown unlistable",
        );
    }
    let collection = crate::lean_build_folders::collect_build_folders(
        crate::lean_build_folders::FolderCollectionRequest {
            owners: &Default::default(),
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY,
            environment: &GuardEnvironment::real(),
            now,
            drive_total_bytes: 4 * crate::lean_policy::FREE_SPACE_BOUND_BYTES,
            free_room: Box::new(|| return Some(u64::MAX)),
            dry_run: false,
            deadline: &a_deadline_that_does_not_pass(),
            deleter: None,
        },
        &mut Vec::new(),
    );
    let _ = child.kill();
    let _ = child.wait();
    fs::set_permissions(&unread, fs::Permissions::from_mode(0o700)).expect("mode");
    let lines: Vec<String> = crate::lean_run_folders::collection_lines(&collection, false);
    for words in [
        "1 built within a day while there is room",
        "1 held by a build lock or a queued build",
        "1 a readable process uses it",
        "1 its timestamps or a profile directory could not be read",
        "1 it was gone before it was judged",
        "1 another refusal kept it",
    ] {
        assert!(said(&lines, words), "{words}: {lines:?}");
    }
    // A folder that cannot be judged stays on every run, so a line names it.
    for named in [&unread, &other] {
        assert!(
            said(&lines, &format!("kept {}", named.display())),
            "{lines:?}"
        );
    }
}

#[test]
fn a_partly_removed_folder_is_counted_apart_from_a_removed_one_and_a_skipped_one() {
    use crate::lean_build_folders::{
        FolderCollection,
        FolderOutcome,
        FolderVerdict,
        RemovalReason,
        count_collection,
    };
    let outcome = |name: &str, verdict: FolderVerdict| {
        return FolderOutcome {
            folder: PathBuf::from(name),
            verdict,
        };
    };
    let mut collection: FolderCollection = FolderCollection {
        outcomes: vec![
            outcome(
                "/base/removed",
                FolderVerdict::Removed {
                    reason: RemovalReason::OlderThanADay,
                    bytes: 1 << 30,
                },
            ),
            outcome(
                "/base/partly",
                FolderVerdict::PartlyRemoved {
                    reason: RemovalReason::OlderThanADay,
                    bytes: 1 << 29,
                    remaining: String::from("one file stayed"),
                },
            ),
            outcome(
                "/base/skipped",
                FolderVerdict::Skip(String::from("a reason")),
            ),
        ],
        given: 10,
        ..FolderCollection::default()
    };
    count_collection(&mut collection);
    let lines: Vec<String> = crate::lean_run_folders::collection_lines(&collection, false);
    for words in [
        "3 of 10 judged",
        "removed 1 (1.00 GiB by disk blocks)",
        "partly removed 1 (0.50 GiB)",
        "skipped 1",
        "partly removed /base/partly: one file stayed",
    ] {
        assert!(said(&lines, words), "{words}: {lines:?}");
    }
}

#[test]
fn a_pass_the_deadline_stops_says_so() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000031", None);
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(0),
        start: base.clone(),
    };
    let report: MechanismReport = crate::lean_run_folders::folder_report(
        &base,
        &options,
        &Deadline::after(options.deadline),
        &GuardEnvironment::real(),
        &crate::lean_build_folders::BackgroundRemovals::new(),
        now_seconds() + 2 * DAY,
        None,
    );
    assert!(
        said(&report.lines, "the deadline passed"),
        "{:?}",
        report.lines
    );
    assert!(tree.exists());
}

#[test]
fn a_dry_run_that_passes_its_deadline_claims_no_recorded_place() {
    // A dry run removes nothing and saves no position, so its last line must not say that a place was recorded.
    let runner = |dry_run: bool| {
        return RunOptions {
            dry_run,
            only: vec![Mechanism::Units],
            deadline: Duration::from_secs(120),
            start: PathBuf::from("/state/checkout"),
        };
    };
    let state: PathBuf = PathBuf::from("/state/cargo-shadow");
    let dry: String = crate::lean_run::deadline_note(&runner(true), Some(&state));
    assert!(!dry.contains("lean-progress"), "{dry}");
    assert!(dry.contains("records no position"), "{dry}");
    let removing: String = crate::lean_run::deadline_note(&runner(false), Some(&state));
    assert!(
        removing.contains(&state.join("lean-progress").display().to_string()),
        "{removing}"
    );
    assert!(!crate::lean_run::deadline_note(&runner(false), None).contains("lean-progress"));
}

#[test]
fn a_folder_under_the_base_that_cannot_be_listed_is_named_and_its_folders_are_not_counted() {
    // A dry run reads the records of which workspace a folder belongs to, so this process states that it has none.
    crate::test_scratch::stated_state_directory::none();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    make_tree(&base, "ab/00000000000001", None);
    let hidden: PathBuf = make_tree(&base, "cd/00000000000002", None);
    let shard: PathBuf = hidden.parent().expect("the shard folder").to_path_buf();
    let readable: Vec<String> = a_pass_over(&base, true);
    assert!(said(&readable, "2 of 2 judged"), "{readable:?}");
    assert!(!said(&readable, "could not be listed"), "{readable:?}");
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o000)).expect("mode");
    if fs::read_dir(&shard).is_ok() {
        fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
        skip_or_fail(
            "this account may list a folder of mode 0o000, so the shard cannot be shown unlistable",
        );
    }
    let denied: Vec<String> = a_pass_over(&base, true);
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
    assert!(said(&denied, "1 of 1 judged"), "{denied:?}");
    assert!(
        denied.iter().any(|line| {
            return line.contains(&shard.display().to_string())
                && line.contains("could not be listed");
        }),
        "{denied:?}"
    );
}

/// The bytes of the file Cargo writes at a build directory's top to mark it as a cache,
/// as copied from a throwaway crate's build for the control that stood here before.
const CARGOS_CACHEDIR_TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n# For information about cache directory tags see https://bford.info/cachedir/\n";

#[test]
fn a_directory_that_holds_nothing_of_cargos_is_left_alone_and_named_in_both_layouts_while_the_folder_beside_it_goes()
 {
    // The pin read asks for the state directory, where the remembered workspaces are.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let shards: [&str; 2] = ["ab", "toolchain/nightly-x/cd"];
    let mut persons: Vec<PathBuf> = Vec::new();
    let mut trees: Vec<PathBuf> = Vec::new();
    for (index, shard) in shards.iter().enumerate() {
        let person: PathBuf = base.join(shard).join("notes-of-mine");
        fs::create_dir_all(person.join("subfolder")).expect("the person's subfolder");
        fs::write(
            person.join("subfolder").join("todo.txt"),
            b"a note of my own\n",
        )
        .expect("the person's file");
        age_everything(&person, now_seconds() - 30 * DAY);
        persons.push(person);
        let tree: PathBuf = make_tree(&base, &format!("{shard}/0000000000001{index}"), None);
        age_everything(&tree, now_seconds() - 30 * DAY);
        trees.push(tree);
    }
    let tagged: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&tagged).expect("the folder Cargo made and wrote nothing else into");
    fs::write(tagged.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    let lines: Vec<String> = a_pass_over(&base, false);
    for (person, tree) in persons.iter().zip(trees.iter()) {
        assert!(
            person.join("subfolder").join("todo.txt").exists(),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|line| {
                return line.contains(&person.display().to_string())
                    && line.contains("not a build folder")
                    && line.contains("left alone");
            }),
            "{lines:?}"
        );
        assert!(!tree.exists(), "{lines:?}");
    }
    assert!(!tagged.exists(), "{lines:?}");
    assert!(said(&lines, "3 of 3 judged"), "{lines:?}");
}

#[test]
fn only_a_cachedir_tag_beginning_with_the_specifications_signature_makes_a_directory_a_build_folder()
 {
    // The pin read asks for the state directory, where the remembered workspaces are.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let persons: PathBuf = base.join("ab").join("notes-of-mine");
    fs::create_dir_all(&persons).expect("the person's directory");
    fs::write(
        persons.join("CACHEDIR.TAG"),
        b"# this folder is my own scratch space\nnot a build directory of any kind\n",
    )
    .expect("a file of the tag's name that is not Cargo's tag");
    let cargos: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&cargos).expect("the folder Cargo made");
    fs::write(cargos.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    let lines: Vec<String> = a_pass_over(&base, false);
    assert!(persons.join("CACHEDIR.TAG").exists(), "{lines:?}");
    assert!(said(&lines, "left alone"), "{lines:?}");
    assert!(!cargos.exists(), "{lines:?}");
}

#[test]
fn a_cachedir_tag_that_is_a_symbolic_link_counts_as_no_tag() {
    // The pin read asks for the state directory, where the remembered workspaces are.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let target: PathBuf = root.path().join("a-file-that-begins-with-the-header");
    fs::write(&target, CARGOS_CACHEDIR_TAG).expect("a file that begins with the header");
    let persons: PathBuf = base.join("ab").join("notes-of-mine");
    fs::create_dir_all(&persons).expect("the person's directory");
    std::os::unix::fs::symlink(&target, persons.join("CACHEDIR.TAG"))
        .expect("a link of the tag's name");
    let cargos: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&cargos).expect("the folder Cargo made");
    fs::write(cargos.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    let lines: Vec<String> = a_pass_over(&base, false);
    assert!(
        fs::symlink_metadata(persons.join("CACHEDIR.TAG"))
            .expect("the entry of the tag's name")
            .file_type()
            .is_symlink(),
        "{lines:?}"
    );
    assert!(said(&lines, "left alone"), "{lines:?}");
    assert!(!cargos.exists(), "{lines:?}");
    assert!(said(&lines, "1 of 1 judged"), "{lines:?}");
}

//endregion
