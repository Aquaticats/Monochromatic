//! The order a lean run takes its mechanisms in:
//! the short ones first,
//! Podman first of them,
//! and the units pass last,
//! so a run that reaches its deadline cuts the pass that can afford to wait instead of the passes behind it.
//! Why:
//! Measured in the first run (2026-11-07T23:52:28-05:00 to 2026-11-08T01:24:39-05:00,
//! `doc/handover/cargo-shadow-lean-build-folders.md`):
//! records and toolchains took 2.5 minutes together,
//! the Podman pass 20.5 minutes,
//! the idle-trees pass 29 minutes,
//! and the units pass was stopped 40 minutes in after about 700 of several thousand profile directories,
//! which in the plan's order starved the Podman pass of the whole three-hour deadline.

use std::{
    collections::HashSet,
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use clap::ValueEnum;
/// The times a link's own record is dated with,
/// and the flag that keeps the call from following the link to the file it names.
use rustix::fs::{
    AtFlags,
    CWD,
    Timespec,
    Timestamps,
    utimensat,
};

use crate::cli::MechanismName;
use crate::lean_build_trees::{
    SourceScopes,
    Tree,
    TreeKind,
};
use crate::lean_command::mechanism_of;
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::{
    Deadline,
    now_seconds,
};
use crate::lean_idle_trees::{
    IdlePolicy,
    KEEP_CAUSES,
    KeepCause,
    KeepReason,
    TreeOutcome,
    TreeVerdict,
    collect_idle_trees,
};
use crate::lean_progress::{
    LongPass,
    Progress,
};
use crate::lean_run::retirement_of;
use crate::lean_run::{
    Mechanism,
    MechanismReport,
    RUN_ORDER,
    RunContext,
    RunOptions,
    deadline_note,
    long_pass,
    run_mechanism,
    run_order,
};
use crate::lean_run_trees::TreeTally;
use crate::lean_run_trees::{
    counted_by_cause,
    tree_report,
    tree_report_with_the_folders_not_listed,
    trees_in_order,
    trees_in_order_with_the_folders_not_listed,
};
use crate::lean_rustup_toolchains::Pins;
use crate::lean_test_support::{
    DAY,
    NOW,
    a_deadline_that_does_not_pass,
    age_everything,
    make_tree,
    real_environment,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// What:
/// `fn trees_of(base: &Path) -> Vec<Tree>` is every tree of a fixture base,
/// in the order a recorded position indexes.
/// Why:
/// The listing carries the run's deadline now,
/// and a fixture base is far smaller than any pass could be cut in,
/// so a control that expects a whole base says so instead of reading the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treesOf = (base: string): Tree[] => treesInOrder(base, aDeadlineThatDoesNotPass()) ?? panic('a fixture base is listed whole');
/// ```
fn trees_of(base: &Path) -> Vec<Tree> {
    let trees: Vec<Tree> = trees_in_order(base, &a_deadline_that_does_not_pass())
        .expect("a fixture base is listed whole");
    return trees;
}

/// What:
/// `fn keyed(toolchain: &str) -> Tree` is a keyed tree whose folder names a toolchain.
/// Why:
/// The retirement of a toolchain is decided from the folder names of the trees that carry them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyed = (toolchain: string): Tree => ({ path: `/base/toolchain/${toolchain}/ab/00000000000001`, kind: { toolchain } });
/// ```
fn keyed(toolchain: &str) -> Tree {
    return Tree {
        path: PathBuf::from(format!("/base/toolchain/{toolchain}/ab/00000000000001")),
        kind: TreeKind::Keyed(String::from(toolchain)),
    };
}

#[test]
fn a_keyed_folder_spelled_with_the_target_triple_is_not_retired_while_its_short_name_is_pinned() {
    // What: `pinned` holds the short name a checkout's lock writes, and the folder is spelled with the whole triple.
    // Why: The shim reaches rustup by either spelling, so the pin is a pin of that nightly whichever spelling the folder has
    // (Low 2 of the alpha.20 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pinned = new Set(['nightly-2026-11-16']);
    // const folder = keyed('nightly-2026-11-16-x86_64-unknown-linux-gnu');
    // ```
    let pinned: HashSet<String> = HashSet::from([String::from("nightly-2026-11-16")]);
    let folder: Tree = keyed("nightly-2026-11-16-x86_64-unknown-linux-gnu");
    assert!(
        retirement_of(std::slice::from_ref(&folder), &Pins::from_names(&pinned))
            .names
            .is_empty(),
        "the pinned nightly's folder is not retired"
    );
    // The short spelling is not retired either, which is the case that already held.
    assert!(
        retirement_of(&[keyed("nightly-2026-11-16")], &Pins::from_names(&pinned))
            .names
            .is_empty(),
        "the short spelling of a pinned nightly is not retired"
    );
    // The positive control: a dated nightly nobody pins is retired in either spelling.
    assert_eq!(
        retirement_of(&[keyed("nightly-2026-11-01")], &Pins::from_names(&pinned)).names,
        HashSet::from([String::from("nightly-2026-11-01")])
    );
    assert_eq!(
        retirement_of(
            &[keyed("nightly-2026-11-01-x86_64-unknown-linux-gnu")],
            &Pins::from_names(&pinned)
        )
        .names,
        HashSet::from([String::from("nightly-2026-11-01-x86_64-unknown-linux-gnu")])
    );
}

/// What:
/// `fn report(base: &Path, why: Vec<PathBuf>) -> Vec<String>` is a dry run's lines over one fixture base.
/// Why:
/// The lines are what a person reads,
/// and a control holds them against what the pass decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = (base: string, why: string[]): string[] => treeReport(treesInOrder(base), 0, { dryRun: true, only: ['trees'], deadline: 120, start: '/', whyTrees: why }, Deadline.after(120), realEnvironment(), sourceScopes(base, join(dirname(base), '.cargo')), new Set()).lines;
/// ```
fn report(
    base: &Path,
    why: Vec<PathBuf>,
) -> Vec<String> {
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: PathBuf::from("/"),
        why_trees: why,
    };
    // What: the base's trees with the folders of it the pass could not list, which the report names.
    // Why: a control of a folder that cannot be listed has to see what the pass says about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = treesInOrderWithTheFoldersNotListed(base);
    // ```
    let listing =
        trees_in_order_with_the_folders_not_listed(base, &a_deadline_that_does_not_pass())
            .expect("a fixture base is listed whole");
    let scopes: SourceScopes = SourceScopes::new(
        base,
        &base.parent().expect("the fixture root").join(".cargo"),
    );
    return tree_report_with_the_folders_not_listed(
        &listing.trees,
        &listing.folders_not_listed,
        &listing.directories_left_alone,
        0,
        &options,
        &Deadline::after(Duration::from_secs(120)),
        &GuardEnvironment::real(),
        &scopes,
        &Pins::from_names(&HashSet::new()),
    )
    .lines;
}

#[test]
fn a_dry_run_counts_the_kept_trees_by_reason_and_answers_for_a_named_one() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-workspace-that-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    // One tree is kept because its workspace exists, whatever its age; one because it has not been idle long enough.
    let present: PathBuf = make_tree(&base, "ab/00000000000001", Some(&alive));
    let young: PathBuf = make_tree(&base, "ab/00000000000002", Some(&root.path().join("gone")));
    let removable: PathBuf = make_tree(&base, "ab/00000000000003", Some(&root.path().join("gone")));
    age_everything(&present, now_seconds() - 90 * DAY);
    age_everything(&young, now_seconds() - 60);
    age_everything(&removable, now_seconds() - 90 * DAY);
    // A tree nothing identifies and that is inside the longer period waits, and its count says that rather than that what names it
    // is gone: the two used to be one phrase a reader could take for abandoned trees (Low 6 of the alpha.21 read).
    let unidentified: PathBuf = make_tree(&base, "ab/00000000000004", None);
    age_everything(&unidentified, now_seconds() - 60);
    let nowhere: PathBuf = root.path().join("not-a-tree-of-this-base");
    let lines: Vec<String> = report(&base, vec![present.clone(), nowhere.clone()]);
    let said: String = lines.join("\n");
    // The count names both kinds of reason, so a reader can see why the rest stayed.
    assert!(
        said.contains("1 its workspace is there, or cannot be shown to be gone"),
        "{said}"
    );
    assert!(
        said.contains("1 what names it is gone or retired, and its period has not passed"),
        "{said}"
    );
    assert!(
        said.contains("1 nothing identifies its workspace, and its period has not passed"),
        "{said}"
    );
    // The named tree's own sentence, and a plain answer for a path that is no tree of the base.
    assert!(
        lines.iter().any(|line| {
            return line.starts_with(&format!(
                "  why {}: kept, because its workspace",
                present.display()
            ));
        }),
        "{said}"
    );
    assert!(
        lines.iter().any(|line| {
            return line
                == &format!(
                    "  why {}: it is not one of the trees of this base",
                    nowhere.display()
                );
        }),
        "{said}"
    );
    // A dry run says plainly what it cannot show, because a real pass removes an origin before it judges the copies after it.
    assert!(
        lines.iter().any(|line| {
            return line.contains("cannot show what a real pass does after it removes an origin");
        }),
        "{said}"
    );
}

#[test]
fn a_run_starts_with_the_short_mechanisms_and_ends_with_the_units_pass() {
    assert_eq!(
        run_order(&[]),
        vec![
            Mechanism::Podman,
            Mechanism::Records,
            Mechanism::Toolchains,
            Mechanism::Trees,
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
        why_trees: Vec::new(),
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
        Some(&Mechanism::Podman),
        "Podman is the first step the run reaches: {reached:?}"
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
        why_trees: Vec::new(),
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
        why_trees: Vec::new(),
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

/// A dependency-information file of one unit of a legacy fixture tree.
fn unit_file(
    tree: &Path,
    package: &str,
    text: &str,
) -> PathBuf {
    let out: PathBuf = tree
        .join("debug")
        .join("build")
        .join(package)
        .join("00000000000000aa")
        .join("out");
    fs::create_dir_all(&out).expect("out directory");
    let path: PathBuf = out.join(format!("{package}.d"));
    fs::write(&path, text).expect("dependency information");
    return path;
}

#[test]
fn a_named_tree_is_answered_however_its_path_is_spelled_and_a_pass_that_stopped_says_so() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-workspace-that-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    let tree: PathBuf = make_tree(&base, "ab/00000000000005", Some(&alive));
    age_everything(&tree, now_seconds() - 90 * DAY);
    // What: a link to the tree, and the tree's own path with a trailing slash.
    // Why: a person names a tree the way the shell completed it, and each of these answered "it is not one of the trees of this base"
    // for a tree of the base (Low 5 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // symlinkSync(tree, link); const lines = report(base, [link, tree + '/']);
    // ```
    let link: PathBuf = root.path().join("a-link-to-the-tree");
    std::os::unix::fs::symlink(&tree, &link).expect("a link to the tree");
    let trailing: PathBuf = PathBuf::from(format!("{}/", tree.display()));
    let lines: Vec<String> = report(&base, vec![link, trailing]);
    let said: String = lines.join("\n");
    assert!(
        !said.contains("it is not one of the trees of this base"),
        "{said}"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line| {
                return line.contains("kept, because");
            })
            .count(),
        2,
        "{said}"
    );
    // The control: a path that really is no tree of the base is answered with the sentence above, so the assertions are not reading an
    // answer the run gives to everything.
    let nowhere: PathBuf = root.path().join("not-a-tree-of-this-base");
    let other: Vec<String> = report(&base, vec![nowhere]);
    assert!(
        other.iter().any(|line| {
            return line.contains("it is not one of the trees of this base");
        }),
        "{other:?}"
    );
    // A tree the deadline stopped the pass before is not "no tree of this base": the position starts after it, so it is not judged
    // and not removed, and the line says which of the two happened.
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(0),
        start: PathBuf::from("/"),
        why_trees: vec![tree.clone()],
    };
    let unjudged: MechanismReport = tree_report(
        &trees_of(&base),
        0,
        &options,
        &Deadline::after(Duration::from_secs(0)),
        &GuardEnvironment::real(),
        &SourceScopes::new(&base, &root.path().join(".cargo")),
        &Pins::from_names(&HashSet::new()),
    );
    assert!(
        unjudged.lines.iter().any(|line| {
            return line.contains("the deadline stopped this pass before it was judged");
        }),
        "{:?}",
        unjudged.lines
    );
}

#[test]
fn a_named_tree_a_dry_run_would_remove_is_answered_with_the_verb_of_a_dry_run() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let removable: PathBuf = make_tree(&base, "ab/00000000000006", Some(&root.path().join("gone")));
    age_everything(&removable, now_seconds() - 90 * DAY);
    // What: the same sentence carries the verb of the run that printed it.
    // Why: a dry run printed a removed tree's reason with no verb at all, so its line and a real pass's line read alike
    // (Low 5 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // assert.ok(report(base, [removable]).some((line) => line.includes('why ' + removable + ': would remove:')));
    // ```
    let lines: Vec<String> = report(&base, vec![removable.clone()]);
    let said: String = lines.join("\n");
    assert!(
        said.contains(&format!("why {}: would remove: ", removable.display())),
        "{said}"
    );
}

#[test]
fn a_pass_counts_every_cause_it_can_keep_a_tree_for() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let policy: IdlePolicy = IdlePolicy {
        idle_seconds: 7 * DAY,
        unidentified_idle_seconds: 21 * DAY,
    };
    // Its workspace is gone and it is a day idle: inside the period a gone workspace waits.
    let within: PathBuf = make_tree(
        &base,
        "ab/00000000000021",
        Some(&root.path().join("gone-one")),
    );
    // Nothing identifies it, and it is a day idle.
    let unidentified: PathBuf = make_tree(&base, "ab/00000000000022", None);
    // A dependency file names a source that is there.
    let source: PathBuf = root
        .path()
        .join("live-workspace")
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
    fs::write(&source, b"").expect("source");
    let present_prerequisite: PathBuf = make_tree(&base, "ab/00000000000023", None);
    unit_file(
        &present_prerequisite,
        "alpha",
        &format!("/out/alpha.d: {}\n", source.display()),
    );
    // A ledger names a workspace that is there.
    let _present_workspace: PathBuf = make_tree(
        &base,
        "ab/00000000000024",
        Some(&root.path().join("live-workspace")),
    );
    // A dependency file is longer than the read's bound, so its leads were not all weighed.
    let unread: PathBuf = make_tree(&base, "ab/00000000000025", None);
    let mut long: String = format!("/out/long.d: {}\n", source.display());
    long.push_str(&"x".repeat(crate::lean_build_trees::DEPENDENCY_FILE_BYTES));
    unit_file(&unread, "long", &long);
    // One tree's record names a workspace inside another, and that one is idle far past the period of a tree nothing identifies.
    let outer: PathBuf = make_tree(&base, "ab/00000000000026", None);
    let inside: PathBuf = outer.join("live-inside");
    fs::create_dir_all(&inside).expect("the workspace inside the outer tree");
    let _guarded: PathBuf = make_tree(&base, "ab/00000000000027", Some(&inside));
    // A retired toolchain's tree whose record is the only thing keeping a workspace inside another tree from going. Its folder name
    // has to be the key of the workspace it records, or its ledger is no record of it.
    let (shard, key) = crate::lean_keyed_folder::workspace_key(&inside);
    let _retired_guard: PathBuf = make_tree(
        &base,
        &format!("toolchain/nightly-old/{shard}/{key}"),
        Some(&inside),
    );
    // A tree kept only because a pin file this pass could not read switched retirement off: its workspace is there, and its
    // toolchain is one no pin names.
    let (frozen_shard, frozen_key) =
        crate::lean_keyed_folder::workspace_key(&root.path().join("live-workspace"));
    let _frozen: PathBuf = make_tree(
        &base,
        &format!("toolchain/nightly-frozen/{frozen_shard}/{frozen_key}"),
        Some(&root.path().join("live-workspace")),
    );
    // A tree nothing identifies and nothing feeds, old enough to go: the control shows a pass that both keeps and removes, so a
    // count of kept trees is not a count of every tree the pass met.
    let _removable: PathBuf = make_tree(&base, "ab/00000000000029", None);
    // Everything is old unless a cause needs a tree inside its period, and those two are made a day old last.
    age_everything(&base, NOW - 30 * DAY);
    for tree in [&within, &unidentified] {
        age_everything(tree, NOW - DAY);
    }
    let mut log: Vec<String> = Vec::new();
    let collection = collect_idle_trees(
        &trees_of(&base),
        &[],
        &SourceScopes::new(&base, &root.path().join(".cargo")),
        &HashSet::from([String::from("nightly-old")]),
        &HashSet::from([String::from("nightly-old"), String::from("nightly-frozen")]),
        &policy,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut log,
    );
    // What: a tree that went between the listing and the judgement cannot be listed, so its outcome is made here, with the cause
    // the pass gives it.
    // Why: the count has to cover every cause a pass can keep a tree for, and this is the one cause no fixture can produce through
    // the listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcomes = [...collection.outcomes, { tree: '/gone-before-judged', verdict: { keep: { cause: 'gone-before-judged', why: 'it was gone before this pass judged it' } } }];
    // ```
    let mut outcomes: Vec<TreeOutcome> = collection.outcomes;
    outcomes.push(TreeOutcome {
        tree: root.path().join("gone-before-judged"),
        verdict: TreeVerdict::Keep(KeepReason {
            cause: KeepCause::GoneBeforeJudged,
            why: String::from("it was gone before this pass judged it"),
        }),
    });
    let counted: Vec<(KeepCause, usize)> = counted_by_cause(&outcomes);
    let mut missing: Vec<String> = Vec::new();
    for cause in KEEP_CAUSES {
        let count: usize = counted
            .iter()
            .filter(|(counted_cause, _)| {
                return *counted_cause == cause;
            })
            .map(|(_, count)| {
                return *count;
            })
            .sum();
        if count == 0 {
            missing.push(format!("{cause:?}"));
        }
    }
    // A cause a pass counts nowhere is a tree whose reason a reader never sees, so every cause is counted here by a tree kept for it.
    assert!(
        missing.is_empty(),
        "counted nowhere: {missing:?} in {counted:?} from {outcomes:?}"
    );
    // What: the counts are of the trees the pass kept, and of nothing else.
    // Why: a count that is short of the kept trees leaves a reader one tree's reason short, and one that is over counts a tree the
    // pass did not keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(counted.reduce((total, [, count]) => total + count, 0), outcomes.filter((outcome) => 'keep' in outcome.verdict).length);
    // ```
    let kept: usize = outcomes
        .iter()
        .filter(|outcome| {
            return matches!(outcome.verdict, TreeVerdict::Keep(_));
        })
        .count();
    assert_eq!(
        counted
            .iter()
            .map(|(_, count)| {
                return *count;
            })
            .sum::<usize>(),
        kept,
        "the counts are of kept trees: {counted:?} from {outcomes:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.contains("would remove tree");
        }),
        "the control needs a tree the pass removes and one it keeps: {log:?}"
    );
}

#[test]
fn a_keyed_folder_spelled_short_is_not_retired_while_a_long_pin_names_it() {
    // What: the folder under the base is `nightly-2026-11-16`, and the pin a checkout's rust-toolchain.toml writes is the same
    // nightly with its triple.
    // Why: a folder judged by its own name alone was retired although that nightly is pinned, and the trees under it went with it
    // (Low 2 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // const pinned = new Set(['nightly-2026-11-16-x86_64-unknown-linux-gnu']);
    // assert.deepEqual(retiredToolchainNames([keyed('nightly-2026-11-16')], pinned), new Set());
    // ```
    let pinned: HashSet<String> =
        HashSet::from([String::from("nightly-2026-11-16-x86_64-unknown-linux-gnu")]);
    assert!(
        retirement_of(&[keyed("nightly-2026-11-16")], &Pins::from_names(&pinned))
            .names
            .is_empty(),
        "a long pin names the short folder"
    );
    // A folder spelled with one triple is another directory, so a pin of a second triple does not name it: the folder goes, which
    // is the control that the spelling test above is not "any pin keeps any folder".
    let other_triple: HashSet<String> =
        HashSet::from([String::from("nightly-2026-11-16-aarch64-apple-darwin")]);
    assert!(
        retirement_of(
            &[keyed("nightly-2026-11-16-x86_64-unknown-linux-gnu")],
            &Pins::from_names(&other_triple)
        )
        .names
        .contains("nightly-2026-11-16-x86_64-unknown-linux-gnu"),
        "a pin of another triple leaves this folder unpinned"
    );
    // And with no pin at all the folder is retired, which is the retirement the first assertion holds back.
    assert!(
        retirement_of(
            &[keyed("nightly-2026-11-16")],
            &Pins::from_names(&HashSet::new())
        )
        .names
        .contains("nightly-2026-11-16")
    );
}

#[test]
fn a_partly_removed_tree_is_counted_apart_from_a_removed_one_and_a_skipped_one() {
    let tally: TreeTally = TreeTally {
        judged: 3,
        kept_by_cause: crate::lean_idle_trees::KEEP_CAUSES
            .iter()
            .map(|cause| {
                return (*cause, 0);
            })
            .collect(),
        given: 10,
        removed: 1,
        bytes: 1 << 30,
        partly: 1,
        partly_bytes: 1 << 29,
        kept: 1,
        skipped: 0,
        gone_lead_with_relative: 0,
    };
    let line: String = tally.line("removed");
    assert!(line.contains("3 of 10 trees judged"), "{line}");
    assert!(
        line.contains("removed 1 (1.00 GiB by disk blocks)"),
        "{line}"
    );
    assert!(
        line.contains("partly removed 1 (0.50 GiB by disk blocks freed, what stayed is named)"),
        "{line}"
    );
    assert!(line.contains("kept 1; skipped 0"), "{line}");
    assert!(
        !line.contains("3 trees read"),
        "the count is what the pass reached, not what the base holds: {line}"
    );
}

#[test]
fn the_two_long_passes_keep_a_position_and_the_short_mechanisms_do_not() {
    assert!(long_pass(Mechanism::Trees).is_some());
    assert!(long_pass(Mechanism::Units).is_some());
    for short in [Mechanism::Records, Mechanism::Toolchains, Mechanism::Podman] {
        assert!(long_pass(short).is_none(), "{short:?}");
    }
}

/// A run of one mechanism over a fixture base.
#[test]
fn a_trees_pass_continues_after_the_recorded_tree_and_starts_at_the_front_without_one() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    let first: PathBuf = make_tree(&base, "ab/00000000000001", Some(&gone));
    let second: PathBuf = make_tree(&base, "ab/00000000000002", Some(&gone));
    let third: PathBuf = make_tree(&base, "ab/00000000000003", Some(&gone));
    for tree in [&first, &second, &third] {
        age_everything(tree, now_seconds() - 30 * DAY);
    }
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: root.path().to_path_buf(),
        why_trees: Vec::new(),
    };
    let environment: GuardEnvironment = GuardEnvironment::real();
    let pinned: Pins = Pins::from_names(&HashSet::new());
    let checkouts: Vec<PathBuf> = vec![root.path().to_path_buf()];
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(first.clone()));
    let resumed: MechanismReport = {
        let context = RunContext {
            options: &options,
            deadline: Deadline::after(options.deadline),
            environment: &environment,
            checkouts: &checkouts,
            pinned: &pinned,
            base: Some(&base),
            cargo_home: &root.path().join(".cargo"),
            rustup_home: root.path(),
            progress: &progress,
        };
        run_mechanism(Mechanism::Trees, &context)
    };
    assert!(
        second.exists() == false && third.exists() == false,
        "the trees after the recorded one went: {resumed:?}"
    );
    assert!(
        first.exists(),
        "the tree the last run stopped at is not judged again by this one"
    );
    assert!(
        resumed.lines.iter().any(|line| {
            return line.contains("this pass started after")
                && line.contains(&first.display().to_string());
        }),
        "{:?}",
        resumed.lines
    );
    assert_eq!(
        resumed.resume_after, None,
        "a pass that finished its list leaves no position behind"
    );
    let front: MechanismReport = {
        let context = RunContext {
            options: &options,
            deadline: Deadline::after(options.deadline),
            environment: &environment,
            checkouts: &checkouts,
            pinned: &pinned,
            base: Some(&base),
            cargo_home: &root.path().join(".cargo"),
            rustup_home: root.path(),
            progress: &Progress::default(),
        };
        run_mechanism(Mechanism::Trees, &context)
    };
    assert!(
        !first.exists(),
        "without a record the pass starts at the front: {front:?}"
    );
    assert!(
        !front.lines.iter().any(|line| {
            return line.contains("this pass started after");
        }),
        "{:?}",
        front.lines
    );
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
        why_trees: Vec::new(),
    };
    let environment: GuardEnvironment = GuardEnvironment::real();
    let pinned: Pins = Pins::from_names(&HashSet::new());
    let checkouts: Vec<PathBuf> = Vec::new();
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
            cargo_home: &root.path().join(".cargo"),
            rustup_home: root.path(),
            progress: &progress,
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

/// A resumed trees pass still holds every workspace the base records as a guard,
/// including the ones recorded by the trees before the position it starts at.
/// Why:
/// A tree is removed only when no other tree's workspace lies inside it,
/// and the trees a resumed pass starts after are still other trees:
/// losing their records with the truncated list let the pass delete a tree that holds live sources.
#[test]
fn a_resumed_trees_pass_keeps_a_tree_that_holds_a_workspace_recorded_before_its_position() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here");
    // The tree that sorts second was built for a workspace that is gone, and another tree's live workspace lies inside it.
    let later: PathBuf = make_tree(&base, "ab/00000000000002", Some(&gone));
    let live: PathBuf = later.join("live-workspace");
    fs::create_dir_all(&live).expect("the live workspace");
    let important: PathBuf = live.join("important.txt");
    fs::write(&important, b"live user source\n").expect("the live workspace's file");
    let earlier: PathBuf = make_tree(&base, "aa/00000000000001", Some(&live));
    for tree in [&earlier, &later] {
        age_everything(tree, now_seconds() - 30 * DAY);
    }
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: root.path().to_path_buf(),
        why_trees: Vec::new(),
    };
    let environment: GuardEnvironment = GuardEnvironment::real();
    let pinned: Pins = Pins::from_names(&HashSet::new());
    let checkouts: Vec<PathBuf> = vec![root.path().to_path_buf()];
    let run_with = |after: Option<PathBuf>| -> MechanismReport {
        let mut progress: Progress = Progress::default();
        progress.set(LongPass::Trees, after);
        let context = RunContext {
            options: &options,
            deadline: Deadline::after(options.deadline),
            environment: &environment,
            checkouts: &checkouts,
            pinned: &pinned,
            base: Some(&base),
            cargo_home: &root.path().join(".cargo"),
            rustup_home: root.path(),
            progress: &progress,
        };
        return run_mechanism(Mechanism::Trees, &context);
    };
    // The positive control: from the front, the base's records keep both trees.
    let whole: MechanismReport = run_with(None);
    assert!(
        whole.lines.iter().any(|line| {
            return line.contains("kept 2");
        }),
        "the guard must keep the tree the live workspace lies inside: {:?}",
        whole.lines
    );
    assert!(
        important.exists(),
        "the live workspace's file survived a pass from the front: {:?}",
        whole.lines
    );
    // The same base, resumed after the tree that records the live workspace.
    let resumed: MechanismReport = run_with(Some(earlier.clone()));
    assert!(
        resumed.lines.iter().any(|line| {
            return line.contains("this pass started after");
        }),
        "{:?}",
        resumed.lines
    );
    assert!(
        resumed.lines.iter().any(|line| {
            return line.contains("kept 1");
        }),
        "the tree the earlier record guards is kept, not removed: {:?}",
        resumed.lines
    );
    assert!(
        later.exists(),
        "a resumed pass keeps a tree another tree's workspace lies inside: {:?}",
        resumed.lines
    );
    assert!(
        important.exists(),
        "the live workspace's file is user data and must survive a resumed pass: {:?}",
        resumed.lines
    );
}

/// What:
/// `fn runner(dry_run: bool) -> RunOptions` is the options of a run that only takes the trees pass.
/// Why:
/// The note is written from the run's own options,
/// so a control needs a whole set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = (dryRun: boolean): RunOptions => ({ dryRun, only: ['trees'], deadline: 120, start: '.' });
/// ```
fn runner(dry_run: bool) -> RunOptions {
    return RunOptions {
        dry_run,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: PathBuf::from("/state/checkout"),
        why_trees: Vec::new(),
    };
}

#[test]
fn a_dry_run_that_passes_its_deadline_claims_no_recorded_place() {
    // A dry run removes nothing and saves no position (`lean_run.rs`, the `options.dry_run` arm of the save),
    // so its last line must not say that a place was recorded.
    let state: PathBuf = PathBuf::from("/state/cargo-shadow");
    // What: the note is handed the run's own options, never a boolean beside them.
    // Why: a call site that passed a literal could say the wrong sentence, and there is no literal to pass here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dry = deadlineNote({ ...options, dryRun: true }, state);
    // ```
    let dry: String = deadline_note(&runner(true), Some(&state));
    assert!(!dry.contains("lean-progress"), "{dry}");
    assert!(dry.contains("records no position"), "{dry}");
    // A run that removes does record it, and its line says where.
    let removing: String = deadline_note(&runner(false), Some(&state));
    assert!(
        removing.contains(&state.join("lean-progress").display().to_string()),
        "{removing}"
    );
    // Without a state directory neither sentence offers a place.
    assert!(!deadline_note(&runner(false), None).contains("lean-progress"));
}

/// Medium 2 of the alpha.22 read:
/// a pass the deadline stops between two trees records the tree it judged,
/// so the next pass goes on from there,
/// and it says so in one line.
/// The clock is this control's own (`arm_lean_clock_after_trees`),
/// and the trees hold no unit,
/// so the count is one tree's own read.
/// The control is the arm with no clock moved,
/// which judges both trees and records no position.
#[test]
fn a_pass_the_deadline_stops_between_two_trees_records_the_tree_it_judged() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-checkout-that-still-exists");
    std::fs::create_dir_all(&alive).expect("the workspace");
    for relative in ["ab/00000000000041", "ab/00000000000042"] {
        let tree: PathBuf = base.join(relative);
        crate::lean_test_support::make_profile(&tree, "debug");
        std::fs::write(
            tree.join(crate::lean_keyed_folder::LEDGER_FILE),
            format!("{}\n", alive.display()),
        )
        .expect("ledger");
        age_everything(&tree, NOW - 5 * DAY);
    }
    let trees: Vec<crate::lean_build_trees::Tree> = trees_of(&base);
    assert_eq!(trees.len(), 2, "{trees:?}");
    let first: PathBuf = trees[0].path.clone();
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(600),
        start: root.path().to_path_buf(),
        why_trees: Vec::new(),
    };
    let report = |clock_after: Option<usize>| -> MechanismReport {
        if let Some(after) = clock_after {
            crate::failpoints::idle_tree_reads::arm_lean_clock_after_trees(after);
        }
        return tree_report(
            &trees_of(&base),
            0,
            &options,
            &Deadline::after(options.deadline),
            &real_environment(),
            &crate::lean_build_trees::SourceScopes::new(&base, &root.path().join(".cargo")),
            &Pins::from_names(&HashSet::new()),
        );
    };
    let stopped: MechanismReport = report(Some(1));
    // A dry run calculates a position for this pass but never saves it.
    // Only the run summary knows whether a later pass can use that position.
    assert!(
        !stopped
            .lines
            .iter()
            .any(|line| return line.contains("the next run continues")),
        "a dry run must not promise to resume from an unsaved position: {:?}",
        stopped.lines
    );
    assert_eq!(
        stopped.resume_after.as_ref(),
        Some(&first),
        "the pass records the tree it judged, so the next one starts after it: {:?}",
        stopped.lines
    );
    assert!(
        stopped.lines.iter().any(|line| {
            return line.contains("the deadline passed after 1 of 2 trees")
                && line.contains(&first.display().to_string());
        }),
        "one line says where the deadline stopped the pass: {:?}",
        stopped.lines
    );
    // The control: with no clock moved the same pass judges both trees and records no position.
    crate::failpoints::idle_tree_reads::disarm_lean_clock();
    let whole: MechanismReport = report(None);
    assert_eq!(whole.resume_after, None, "{:?}", whole.lines);
    assert!(
        whole.lines.iter().any(|line| {
            return line.contains("2 of 2 trees judged");
        }),
        "{:?}",
        whole.lines
    );
}

/// Medium 3 of the alpha.22 read:
/// a tree whose only absolute lead is gone,
/// while its own sources are listed relative to the compiler's directory,
/// reaches the seven-day bar,
/// and a tree that lists nothing relative reaches the same bar on the same evidence.
/// The difference the reader cannot see is the one the summary now counts:
/// the line says how many judged trees were removed on a gone absolute lead whose files also listed relative prerequisites,
/// which is the number the owner decides the bar from.
/// A dry run and a real pass both print it.
#[test]
fn the_summary_counts_trees_judged_on_a_gone_lead_whose_files_also_list_relative_prerequisites() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let gone: PathBuf = root.path().join("no-longer-here/src/lib.rs");
    for (relative, with_a_relative_prerequisite) in
        [("ab/00000000000051", true), ("ab/00000000000052", false)]
    {
        let tree: PathBuf = make_tree(&base, relative, None);
        let profile: PathBuf = tree.join("debug");
        let file: PathBuf = profile.join("deps").join("alpha.d");
        std::fs::create_dir_all(file.parent().expect("deps")).expect("deps");
        let rule: String = if with_a_relative_prerequisite {
            format!(
                "{}/alpha.d: {} src/lib.rs\n\n",
                tree.display(),
                gone.display()
            )
        } else {
            format!("{}/alpha.d: {}\n\n", tree.display(), gone.display())
        };
        std::fs::write(&file, rule).expect("dependency information");
        age_everything(&tree, now_seconds() - 10 * DAY);
    }
    let trees: Vec<crate::lean_build_trees::Tree> = trees_of(&base);
    assert_eq!(trees.len(), 2, "{trees:?}");
    let options: RunOptions = RunOptions {
        dry_run: true,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(600),
        start: root.path().to_path_buf(),
        why_trees: Vec::new(),
    };
    let dry: MechanismReport = tree_report(
        &trees,
        0,
        &options,
        &Deadline::after(options.deadline),
        &real_environment(),
        &crate::lean_build_trees::SourceScopes::new(&base, &root.path().join(".cargo")),
        &Pins::from_names(&HashSet::new()),
    );
    assert!(
        dry.lines.iter().any(|line| {
            return line.contains("would remove 2 (");
        }),
        "both trees reach the seven-day bar: {:?}",
        dry.lines
    );
    let counted: Vec<&String> = dry
        .lines
        .iter()
        .filter(|line| {
            return line.contains("relative prerequisites");
        })
        .collect();
    assert_eq!(
        counted.len(),
        1,
        "one line counts the trees of this shape: {:?}",
        dry.lines
    );
    assert!(
        counted[0].contains(": 1 tree(s) judged on that evidence,"),
        "one of the two trees lists a relative prerequisite: {}",
        counted[0]
    );
    // What: the line says the count is of the trees the evidence judged, including a tree a real pass then skips.
    // Why: it counted at the decision and before the guards and the lock, so it counted trees the sentence left out, and a person
    // weighing the seven-day bar from it read the number as removals (Low 5 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(counted[0].includes('or were skipped'));
    // ```
    assert!(
        counted[0].contains("or were skipped"),
        "the line says a skipped tree is counted too: {}",
        counted[0]
    );
    // The control: the same base with no relative prerequisite anywhere counts none.
    let second: PathBuf = root.path().join("base-without-relative");
    let plain: PathBuf = make_tree(&second, "ab/00000000000053", None);
    std::fs::write(
        plain.join("debug").join("deps").join("alpha.d"),
        format!("{}/alpha.d: {}\n\n", plain.display(), gone.display()),
    )
    .expect("dependency information");
    age_everything(&plain, now_seconds() - 10 * DAY);
    let without: MechanismReport = tree_report(
        &trees_of(&second),
        0,
        &options,
        &Deadline::after(options.deadline),
        &real_environment(),
        &crate::lean_build_trees::SourceScopes::new(&second, &root.path().join(".cargo")),
        &Pins::from_names(&HashSet::new()),
    );
    assert!(
        without.lines.iter().any(|line| {
            return line.contains("relative prerequisites")
                && line.contains(": 0 tree(s) judged on that evidence,");
        }),
        "{:?}",
        without.lines
    );
}

/// Low 7 of the alpha.22 read:
/// `--why-tree` knew a tree by every spelling the README promises while the tree existed,
/// and after a real removal only by the link spelling and a trailing slash:
/// a `..` spelling through the real name of a linked base answered "it is not one of the trees of this base".
/// Every component of a spelling is resolved against what is there,
/// so the directory that holds the removed tree still resolves the link it is reached through.
/// The control is the same comparison against another tree,
/// and one against a tree that never existed.
#[test]
fn a_removed_tree_is_named_by_every_spelling_of_a_linked_base() {
    let root = scratch();
    let real: PathBuf = root.path().join("real-base");
    let shard: PathBuf = real.join("ab");
    let tree: PathBuf = shard.join("00000000000071");
    std::fs::create_dir_all(&tree).expect("the tree");
    let link: PathBuf = root.path().join("base-link");
    std::os::unix::fs::symlink(&real, &link).expect("the link");
    // The tree goes, as a real pass leaves it, and both spellings still have to name it.
    std::fs::remove_dir_all(&tree).expect("the removal");
    for spelling in [
        link.join("ab").join("00000000000071"),
        real.join("ab").join("00000000000071"),
        shard.join("..").join("ab").join("00000000000071"),
        root.path()
            .join("base-link")
            .join("ab")
            .join("..")
            .join("ab")
            .join("00000000000071"),
    ] {
        assert!(
            crate::lean_run_trees::same_tree(&link.join("ab").join("00000000000071"), &spelling),
            "{} names the tree the pass judged",
            spelling.display()
        );
    }
    // The control: another tree of the same base is not it, and neither is a name that never existed.
    assert!(!crate::lean_run_trees::same_tree(
        &link.join("ab").join("00000000000071"),
        &link.join("ab").join("00000000000072")
    ));
    assert!(!crate::lean_run_trees::same_tree(
        &link.join("ab").join("00000000000071"),
        &root
            .path()
            .join("no-such-base")
            .join("ab")
            .join("00000000000071")
    ));
}

/// Medium 3 of the second-pass read of `0.1.5-alpha.25`,
/// in the trees pass:
/// a folder under the base that is there and cannot be listed hides the trees inside it,
/// and the pass left them out of its counts with no line at all,
/// so a person read `idle trees: 1 of 1 trees judged` where the same base with a listable folder says two.
/// The lines name the folder now,
/// and the counts are what they were.
#[test]
fn a_folder_under_the_base_that_cannot_be_listed_is_named_and_its_trees_are_not_counted() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let alive: PathBuf = root.path().join("a-workspace-that-exists");
    fs::create_dir_all(&alive).expect("the workspace");
    // What: one tree in a shard the pass can list, and a second shard holding a tree nothing can list.
    // Why: the second tree is the one that vanished from the counts, and the control needs the first to show the count moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = makeTree(base, 'ab/00000000000001', alive); const hiddenTree = makeTree(base, 'cd/00000000000002', alive);
    // ```
    let kept: PathBuf = make_tree(&base, "ab/00000000000001", Some(&alive));
    let hidden_tree: PathBuf = make_tree(&base, "cd/00000000000002", Some(&alive));
    let shard: PathBuf = hidden_tree
        .parent()
        .expect("the shard folder")
        .to_path_buf();
    age_everything(&base, NOW);
    // The control: both shards are listable, so both trees are counted.
    let readable: Vec<String> = report(&base, Vec::new());
    assert!(
        readable.iter().any(|line| {
            return line.contains("2 of 2 trees judged");
        }),
        "{readable:?}"
    );
    assert!(
        !readable.iter().any(|line| {
            return line.contains("could not be listed");
        }),
        "a base every folder of which can be listed names no folder: {readable:?}"
    );
    // What: the shard folder holding the second tree is there and denies a listing of it.
    // Why: the tree behind it is not counted, and the finding is that nothing said so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(shard, 0o000); const lines = report(base, []);
    // ```
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o000)).expect("mode");
    // What: whether this account lists the mode-000 shard anyway occupies this control.
    // Why: a run as root does, and the hidden tree is then counted instead of left out (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readdirSync(shard)) skipOrFail('this account may list a folder of mode 0o000...')
    // ```
    if fs::read_dir(&shard).is_ok() {
        fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
        skip_or_fail(
            "this account may list a folder of mode 0o000, as a test run as root does, so the shard cannot be shown unlistable",
        );
    }
    let denied: Vec<String> = report(&base, Vec::new());
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
    assert!(
        denied.iter().any(|line| {
            return line.contains("1 of 1 trees judged");
        }),
        "the tree behind the folder is not counted, as before: {denied:?}"
    );
    assert!(
        denied.iter().any(|line| {
            return line.contains(&shard.display().to_string())
                && line.contains("could not be listed");
        }),
        "a line names the folder whose trees were not judged: {denied:?}"
    );
    assert!(
        !denied.iter().any(|line| {
            return line.contains(&kept.display().to_string());
        }),
        "the tree the pass did judge is not named as one behind such a folder: {denied:?}"
    );
    // The second control: a folder that is not there is not named, because only the file system's own answer of absence is one.
    let other: PathBuf = root.path().join("base-without-a-second-shard");
    fs::create_dir_all(&other).expect("the second base");
    make_tree(&other, "ab/00000000000003", Some(&alive));
    let alone: Vec<String> = report(&other, Vec::new());
    assert!(
        !alone.iter().any(|line| {
            return line.contains("could not be listed");
        }),
        "a base with nothing missing names no folder: {alone:?}"
    );
}

/// What:
/// `fn a_pass_over(base: &Path) -> MechanismReport` runs the trees mechanism over one fixture base,
/// as the run's own dispatch runs it,
/// and answers the lines and position it reported.
/// Why:
/// The control below is about what a pass does to a directory of a person's beside a build tree,
/// so it takes the pass the run takes and not one step of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPassOver = (base: string): MechanismReport => runMechanism('trees', { options: { dryRun: false, only: ['trees'], deadline: 120, start: dirname(base), whyTrees: [] }, deadline: Deadline.after(120), environment: realEnvironment(), checkouts: [dirname(base)], pinned: new Pins([]), base, cargoHome: join(dirname(base), '.cargo'), rustupHome: dirname(base), progress: new Progress() });
/// ```
fn a_pass_over(base: &Path) -> MechanismReport {
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(120),
        start: base.to_path_buf(),
        why_trees: Vec::new(),
    };
    let environment: GuardEnvironment = real_environment();
    let pinned: Pins = Pins::from_names(&HashSet::new());
    let checkouts: Vec<PathBuf> = vec![base.to_path_buf()];
    let context: RunContext = RunContext {
        options: &options,
        deadline: Deadline::after(options.deadline),
        environment: &environment,
        checkouts: &checkouts,
        pinned: &pinned,
        base: Some(base),
        cargo_home: &base.join(".cargo"),
        rustup_home: base,
        progress: &Progress::default(),
    };
    return run_mechanism(Mechanism::Trees, &context);
}

/// The bytes of the file Cargo writes at a build directory's top to mark it as a cache.
/// Why:
/// A tree whose build was cut short holds this file and nothing else,
/// and the control of the state beside it needs one,
/// so the file is the real one:
/// copied from a throwaway crate built with `CARGO_BUILD_BUILD_DIR` set on the machine this round rented.
const CARGOS_CACHEDIR_TAG: &str = "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n# For information about cache directory tags see https://bford.info/cachedir/\n";

/// What:
/// `fn set_the_links_own_time(link: &Path, seconds: i64)` sets the access and modification time of a symbolic link itself,
/// and leaves the record of the file it names as it was.
/// Why:
/// `set_time` opens the path,
/// and an open follows a link,
/// so a fixture whose age must be the link's own,
/// such as a link the pass is asked to read a time from,
/// is dated by this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setTheLinksOwnTime = (link: string, seconds: number): void => lutimesSync(link, seconds, seconds);
/// ```
fn set_the_links_own_time(
    link: &Path,
    seconds: i64,
) {
    // What: `Timespec` is a moment as whole seconds plus nanoseconds, and `moment` is the one moment both times of the entry are
    // set to.
    // Why: `utimensat` takes a moment per time it writes, and the nanosecond count must be under a second, so a whole second is
    // stated rather than left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moment = { sec: seconds, nsec: 0 };
    // ```
    let moment: Timespec = Timespec {
        tv_sec: seconds,
        tv_nsec: 0,
    };
    // What: `Timestamps` is the pair `utimensat` writes: the entry's last access and its last modification.
    // Why: the pass reads modification times, and a pair keeps the access time from being left at now by a call that is about the
    // other time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const times = { lastAccess: moment, lastModification: moment };
    // ```
    let times: Timestamps = Timestamps {
        last_access: moment,
        last_modification: moment,
    };
    // What: `utimensat(CWD, link, &times, AtFlags::SYMLINK_NOFOLLOW)` writes those two times on the entry that path names, where
    // an open would have written the file the link names, and `.expect(..)` ends the test naming the call if the kernel refuses.
    // Why: this is the one way a fixture dates a link itself, and no reader here may follow a link whose age is what it is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // utimensat(CWD, link, times, AtFlags.SYMLINK_NOFOLLOW);
    // ```
    utimensat(CWD, link, &times, AtFlags::SYMLINK_NOFOLLOW).expect("set the link's own time");
}

/// The state issue 6440's fifteenth row is about:
/// a directory of a person's under a shard of the base,
/// holding nothing Cargo writes and nothing of this tool's,
/// was listed as a build tree,
/// judged as a tree nothing identifies,
/// and removed once it had been idle longer than that bar,
/// with no copy of what it held.
/// The control is that directory in both layouts of the base,
/// each beside a real build tree of the same age:
/// the directory stays and a line names it as one this pass leaves alone,
/// and the tree beside it goes as it did.
/// A third directory holding only the tag Cargo writes is the arm that still goes,
/// so the question is about what a tree holds and not about names or emptiness.
#[test]
fn a_directory_that_holds_nothing_of_cargos_is_left_alone_and_named_in_both_layouts_while_the_tree_beside_it_goes()
 {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: the two shards the base's trees are read below, one in each of its layouts:
    // Cargo's own two-hex-digit folder and the toolchain folder the shadow keys.
    // Why: the two layouts take different code paths, so a question asked of one and not the other would go unseen by a control of one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shards: string[] = ['ab', 'toolchain/nightly-x/cd'];
    // ```
    let shards: [&str; 2] = ["ab", "toolchain/nightly-x/cd"];
    let mut persons: Vec<PathBuf> = Vec::new();
    let mut trees: Vec<PathBuf> = Vec::new();
    for (index, shard) in shards.iter().enumerate() {
        // What: the directory of a person's, holding one file inside one subfolder and nothing else.
        // Why: it is the state itself, and the file is what the control shows was never removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const person = join(base, shard, 'notes-of-mine'); mkdirSync(join(person, 'subfolder'), { recursive: true }); writeFileSync(join(person, 'subfolder', 'todo.txt'), 'a note of my own\n');
        // ```
        let person: PathBuf = base.join(shard).join("notes-of-mine");
        fs::create_dir_all(person.join("subfolder")).expect("the person's subfolder");
        fs::write(
            person.join("subfolder").join("todo.txt"),
            b"a note of my own\n",
        )
        .expect("the person's file");
        // What: `age_everything(&person, now - 30 days)` dates the directory and the file in it past every idle bar this tool has.
        // Why: the bar is not what the control is about, so it may not be what the directory was kept by.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ageEverything(person, nowSeconds() - 30 * DAY);
        // ```
        age_everything(&person, now_seconds() - 30 * DAY);
        persons.push(person);
        // What: a real build tree of the same age beside it, made as a build makes one and named by the key of nothing.
        // Why: it is the control that the pass still removes what it removed before, in the same layout and at the same age.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tree = makeTree(base, `${shard}/0000000000001${index}`, undefined); ageEverything(tree, nowSeconds() - 30 * DAY); trees.push(tree);
        // ```
        let tree: PathBuf = make_tree(&base, &format!("{shard}/0000000000001{index}"), None);
        age_everything(&tree, now_seconds() - 30 * DAY);
        trees.push(tree);
    }
    // What: a tree whose build was cut short after Cargo made the directory, holding `CACHEDIR.TAG` and nothing else:
    // the bytes of that file are the ones Cargo writes, copied from a build of a throwaway crate on the machine this round
    // rented.
    // Why: such a directory holds something of Cargo's and is still a build tree this pass judges and removes, which is the
    // arm that keeps the question above from being a rule about names or about emptiness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagged = join(base, 'ab', '00000000000019'); mkdirSync(tagged, { recursive: true }); writeFileSync(join(tagged, 'CACHEDIR.TAG'), CARGOS_CACHEDIR_TAG); ageEverything(tagged, nowSeconds() - 30 * DAY);
    // ```
    let tagged: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&tagged).expect("the tree Cargo made and wrote nothing else into");
    fs::write(tagged.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    age_everything(&tagged, now_seconds() - 30 * DAY);
    let report: MechanismReport = a_pass_over(&base);
    for (person, tree) in persons.iter().zip(trees.iter()) {
        assert!(
            person.join("subfolder").join("todo.txt").exists(),
            "a directory of a person's that holds nothing of Cargo's is not this pass's to remove: {person:?} {:?}",
            report.lines
        );
        assert!(
            report.lines.iter().any(|line| {
                return line.contains(&person.display().to_string())
                    && line.contains("not a build tree")
                    && line.contains("left alone");
            }),
            "a line names the directory it left alone: {:?}",
            report.lines
        );
        assert!(
            !tree.exists(),
            "a build tree beside it, as idle, goes as it did: {tree:?} {:?}",
            report.lines
        );
    }
    assert!(
        !tagged.exists(),
        "a directory holding only the tag Cargo writes is still a build tree and goes: {tagged:?} {:?}",
        report.lines
    );
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("3 of 3 trees judged");
        }),
        "the three build trees are judged and no directory of a person's is: {:?}",
        report.lines
    );
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("removed 3");
        }),
        "all three build trees are removed: {:?}",
        report.lines
    );
}

/// The state Low 3 of the second-pass read of `0.1.5-alpha.35` is about:
/// a directory of a person's under a shard of the base that holds a file named `CACHEDIR.TAG`,
/// a name any program may use for a cache of its own,
/// was taken for a build tree that nothing identifies and,
/// once it had been idle longer than that bar,
/// removed,
/// while the README says a directory holding none of the files Cargo writes at a build directory's top is left alone.
/// What makes a file of that name Cargo's own is the signature the Cache Directory Tagging specification requires at its
/// beginning,
/// at version 0.6 of `https://bford.info/cachedir/`,
/// which is what Cargo writes there
/// (`crates/cargo-util/src/paths.rs:781` of Cargo's commit `17f7fa48a1bc3040f13acd3dcc62f335db328c70`).
/// The control is two directories of one base:
/// one holding only a tag of that name whose content is not that signature,
/// which stays and is named as one the pass left alone,
/// and one holding the tag Cargo writes,
/// which begins with it,
/// which is judged and goes as it did.
#[test]
fn only_a_cachedir_tag_beginning_with_the_specifications_signature_makes_a_directory_a_tree() {
    // What: `stated_state_directory::own()` puts the records the pass reads in a state directory of this test's own.
    // Why: this tool's state directory is read from the environment, which a test process takes from this account, so a verdict
    // that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    // What: `scratch()` is a fixture root of this test's own, removed when its guard drops, and `base` is the one build base the
    // pass reads.
    // Why: a pass answers about the base it is given, so two directories of one base are the whole of the state this control is
    // about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch(); const base = join(root.path(), 'base');
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: the directory of a person's, under a two-hex-digit shard of the base, holding one file named `CACHEDIR.TAG` and nothing
    // else, whose content is not the signature the Cache Directory Tagging specification gives.
    // Why: it is the state itself: the name is a convention any program may use, and this directory holds nothing of Cargo's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const persons = join(base, 'ab', 'notes-of-mine'); mkdirSync(persons, { recursive: true }); writeFileSync(join(persons, 'CACHEDIR.TAG'), '# this folder is my own scratch space\nnot a build directory of any kind\n');
    // ```
    let persons: PathBuf = base.join("ab").join("notes-of-mine");
    fs::create_dir_all(&persons).expect("the person's directory");
    fs::write(
        persons.join("CACHEDIR.TAG"),
        b"# this folder is my own scratch space\nnot a build directory of any kind\n",
    )
    .expect("a file of the tag's name that is not Cargo's tag");
    // What: `age_everything(&persons, now - 30 days)` dates that directory and its file past every idle bar this tool has.
    // Why: the bar may not be what kept the directory, or a test of the signature would pass on the age alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ageEverything(persons, nowSeconds() - 30 * DAY);
    // ```
    age_everything(&persons, now_seconds() - 30 * DAY);
    // What: a directory holding the tag Cargo writes at a build directory's top, which begins with that signature, and nothing else
    // in it.
    // Why: it is the arm that still goes, so the question above is about what the file holds and not about its name or about the
    // directory being empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargos = join(base, 'ab', '00000000000019'); mkdirSync(cargos, { recursive: true }); writeFileSync(join(cargos, 'CACHEDIR.TAG'), CARGOS_CACHEDIR_TAG);
    // ```
    let cargos: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&cargos).expect("the tree Cargo made and wrote nothing else into");
    fs::write(cargos.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    // What: `age_everything(&cargos, now - 30 days)` dates it by the same age, so both directories meet the same bar.
    // Why: two arms of one question that are judged at different ages would differ for a reason the question is not about.
    age_everything(&cargos, now_seconds() - 30 * DAY);
    let report: MechanismReport = a_pass_over(&base);
    // What: the person's file is there after the pass ran, which is what being left alone means for a directory this pass removes.
    // Why: a removal is the loss this control is about, and it is the one thing no line of the report can undo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(existsSync(join(persons, 'CACHEDIR.TAG')), 'a directory of a person\'s holding a foreign tag is not this pass\'s to remove');
    // ```
    assert!(
        persons.join("CACHEDIR.TAG").exists(),
        "a directory of a person's holding a file named CACHEDIR.TAG that does not begin with the specification's signature is not this pass's to remove: {persons:?} {:?}",
        report.lines
    );
    // What: a line names that directory, so a person reads which directory the pass kept out of its judgement and on what evidence.
    // Why: a directory nothing is said about reads as one the pass forgot, and the sentence is the pass's own answer about it.
    assert!(
        report.lines.iter().any(|line| {
            return line.contains(&persons.display().to_string())
                && line.contains("not a build tree")
                && line.contains("left alone");
        }),
        "a line names the directory it left alone: {:?}",
        report.lines
    );
    // What: the directory holding Cargo's own tag is gone, as a tree nothing identifies goes after the idle bar.
    // Why: the signature is what makes the file Cargo's, so a rule that stopped judging every tag would keep every real tree's
    // folder too.
    assert!(
        !cargos.exists(),
        "a directory holding the tag Cargo writes, which begins with the signature, is still a build tree and goes: {cargos:?} {:?}",
        report.lines
    );
}

/// The state the merge of `3a64bf384c` named and no recorded run has met:
/// a directory of a person's under a shard of the base whose `CACHEDIR.TAG` is a symbolic link to a file that begins with the
/// Cache Directory Tagging specification's header.
/// The tag is asked about in two steps,
/// and both of them refuse a link:
/// the entry's own record is read with `fs::symlink_metadata`,
/// which answers a link as no tag,
/// and the bytes are then read through `read_unlinked_small_bytes`,
/// whose open carries `O_NOFOLLOW` (`open_regular(path, false)` in `src/lean_text.rs`)
/// and so answers a link as an error rather than the bytes the link names.
/// The second of the two is what keeps a regular tag file swapped for a link between them no tag
/// (`the_read_of_a_tags_first_bytes_answers_an_error_for_a_link_rather_than_the_bytes_it_names`),
/// and this control covers the other state of the two:
/// a link standing at that name when both questions are asked.
/// The bytes of the file the link names would answer for a file the directory does not hold at that name,
/// which is what the reader that followed a link did here before either refusal existed.
/// At version 0.6 of `https://bford.info/cachedir/`,
/// the specification requires the tag to be "an ordinary file",
/// and not a symbolic link,
/// and Cargo's own reader refuses one before it opens anything
/// (`src/ops/cargo_clean.rs:162` to `:165` at Cargo's commit `17f7fa48a1bc3040f13acd3dcc62f335db328c70`).
/// So a directory of a person's holding such a link was judged a build tree nothing identifies,
/// and removed once it had been idle longer than that bar.
/// The control is two directories of one base and one age:
/// the directory of a person's holding that link,
/// which stays and is named as one the pass left alone,
/// and one holding the very bytes Cargo writes in a regular file of that name,
/// which is judged and goes as it did,
/// so the question is about a link and not about the tag,
/// its name or the header's bytes.
/// The link's own record is dated thirty days back,
/// because the age rule reads the times of the entries a folder holds:
/// a link left at now is a directory the pass keeps for its freshness whatever it holds,
/// and the control would show nothing.
#[test]
fn a_cachedir_tag_that_is_a_symbolic_link_counts_as_no_tag() {
    // What: `stated_state_directory::own()` puts the records the pass reads in a state directory of this test's own.
    // Why: this tool's state directory is read from the environment, which a test process takes from this account, so a verdict
    // that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    // What: `scratch()` is a fixture root of this test's own, removed when its guard drops, and `base` is the one build base the
    // pass reads.
    // Why: a pass answers about the base it is given, so two directories of one base are the whole of the state this control is
    // about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch(); const base = join(root.path(), 'base');
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: `target` is a regular file outside the base whose first bytes are the ones Cargo writes into a `CACHEDIR.TAG`,
    // and `.expect(...)` ends the test naming that write if the file cannot be made.
    // Why: the link the directory of a person's holds must name a file that really begins with the header, or the read would
    // answer the same for a reason this control is not about, and a target outside the base keeps the base's shards free of
    // another tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(root.path(), 'a-file-that-begins-with-the-header'); writeFileSync(target, CARGOS_CACHEDIR_TAG);
    // ```
    let target: PathBuf = root.path().join("a-file-that-begins-with-the-header");
    fs::write(&target, CARGOS_CACHEDIR_TAG)
        .expect("a file that begins with the header Cargo writes");
    // What: the directory of a person's, under a two-hex-digit shard of the base, holding one entry named `CACHEDIR.TAG` that is a
    // symbolic link to that file, and nothing else;
    // `&target` lends the path to the call, which copies nothing and answers once the link exists.
    // Why: it is the state itself: the directory holds no regular file of Cargo's at that name, only a link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const persons = join(base, 'ab', 'notes-of-mine'); mkdirSync(persons, { recursive: true }); symlinkSync(target, join(persons, 'CACHEDIR.TAG'));
    // ```
    let persons: PathBuf = base.join("ab").join("notes-of-mine");
    fs::create_dir_all(&persons).expect("the person's directory");
    std::os::unix::fs::symlink(&target, persons.join("CACHEDIR.TAG"))
        .expect("a link of the tag's name");
    // What: `age_everything(&persons, now - 30 days)` dates that directory past every idle bar this tool has, and
    // `set_the_links_own_time` dates the link's own record, because the age rule reads the times of the entries a folder holds and
    // an open of the link would have dated the file it names instead.
    // Why: the bar may not be what kept the directory, or a test of the link would pass on the age alone, and a link left at now is
    // a directory the pass keeps for its freshness whatever it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ageEverything(persons, nowSeconds() - 30 * DAY); setTheLinksOwnTime(join(persons, 'CACHEDIR.TAG'), nowSeconds() - 30 * DAY);
    // ```
    age_everything(&persons, now_seconds() - 30 * DAY);
    set_the_links_own_time(&persons.join("CACHEDIR.TAG"), now_seconds() - 30 * DAY);
    // What: a directory holding those same bytes in a regular file of the tag's name, and nothing else, at the same age.
    // Why: it is the arm that still goes, so a rule that stopped reading the tag at all would fail here: the arrangement can tell
    // the two directories apart, and the header's bytes are the same on both sides of the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargos = join(base, 'ab', '00000000000019'); mkdirSync(cargos, { recursive: true }); writeFileSync(join(cargos, 'CACHEDIR.TAG'), CARGOS_CACHEDIR_TAG);
    // ```
    let cargos: PathBuf = base.join("ab").join("00000000000019");
    fs::create_dir_all(&cargos).expect("the tree Cargo made and wrote nothing else into");
    fs::write(cargos.join("CACHEDIR.TAG"), CARGOS_CACHEDIR_TAG).expect("the tag Cargo writes");
    // What: `age_everything(&cargos, now - 30 days)` dates it by the same age, so both directories meet the same bar.
    // Why: two arms of one question that are judged at different ages would differ for a reason the question is not about.
    age_everything(&cargos, now_seconds() - 30 * DAY);
    let report: MechanismReport = a_pass_over(&base);
    // What: the directory of a person's is there after the pass ran, which is what being left alone means for a directory this
    // pass removes.
    // Why: a removal is the loss this control is about, and it is the one thing no line of the report can undo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(existsSync(persons), "a directory of a person's holding a link of the tag's name is not this pass's to remove");
    // ```
    assert!(
        persons.exists(),
        "a directory of a person's holding a link of the tag's name is not this pass's to remove: {persons:?} {:?}",
        report.lines
    );
    // What: `.file_type().is_symlink()` reads the entry's own record without following the link, so the answer is about the entry
    // the directory holds and not about the file it names.
    // Why: the state is the link itself, and a pass that left the directory alone by replacing the link would have answered a
    // different directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(lstatSync(join(persons, 'CACHEDIR.TAG')).isSymbolicLink(), 'the entry of the tag\'s name is still a symbolic link');
    // ```
    assert!(
        fs::symlink_metadata(persons.join("CACHEDIR.TAG"))
            .expect("the entry of the tag's name")
            .file_type()
            .is_symlink(),
        "the entry of the tag's name is still the symbolic link the directory held: {persons:?} {:?}",
        report.lines
    );
    // What: a line names that directory, so a person reads which directory the pass kept out of its judgement and on what evidence.
    // Why: a directory nothing is said about reads as one the pass forgot, and the sentence is the pass's own answer about it.
    assert!(
        report.lines.iter().any(|line| {
            return line.contains(&persons.display().to_string())
                && line.contains("not a build tree")
                && line.contains("left alone");
        }),
        "a line names the directory it left alone: {:?}",
        report.lines
    );
    // What: the directory holding the tag Cargo writes, which begins with the same signature, is gone, as a tree nothing
    // identifies goes after the idle bar.
    // Why: the signature is what makes the file Cargo's, so a rule that answered no tag for every link by answering no tag at all
    // would keep every real tree's folder too, and this directory is the arm that shows the read still happens.
    assert!(
        !cargos.exists(),
        "a directory holding the tag Cargo writes in a regular file of that name is still a build tree and goes: {cargos:?} {:?}",
        report.lines
    );
    // What: the pass judged one tree and removed one, where the base holds two directories of one age.
    // Why: the count is what tells a directory the pass answered for from one it never looked at, and a run that judged the
    // person's directory would count two here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(report.lines.some((line) => line.includes('1 of 1 trees judged') && line.includes('removed 1')), 'only the tree holding Cargo\'s tag is judged and removed');
    // ```
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("1 of 1 trees judged") && line.contains("removed 1");
        }),
        "only the tree holding Cargo's tag is judged and removed: {:?}",
        report.lines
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
    for mechanism in [Mechanism::Records, Mechanism::Podman, Mechanism::Units] {
        let (pins, blocked): (Pins, Vec<String>) = super::pins_for_run(
            &[mechanism],
            std::slice::from_ref(&checkout),
            &settings,
            None,
            &fallback,
            &deadline,
        );
        assert!(
            pins.files_not_read.is_empty() && pins.unread_reason().is_none() && blocked.is_empty(),
            "{mechanism:?} read pin files: {:?} {blocked:?}",
            pins.files_not_read
        );
    }
    for mechanism in [Mechanism::Toolchains, Mechanism::Trees] {
        let (pins, _): (Pins, Vec<String>) = super::pins_for_run(
            &[mechanism],
            std::slice::from_ref(&checkout),
            &settings,
            None,
            &fallback,
            &deadline,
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
        );
    let read_why: String = complete
        .unread_reason()
        .expect("the malformed lock is read when time is left");
    assert!(read_why.contains(&lock.display().to_string()), "{read_why}");
    assert!(!read_why.contains("deadline passed"), "{read_why}");
}
