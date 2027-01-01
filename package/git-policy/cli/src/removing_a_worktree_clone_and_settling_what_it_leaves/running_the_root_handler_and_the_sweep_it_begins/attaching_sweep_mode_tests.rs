//! What:
//!  Controls of the sweep mode:
//!  the places it reads,
//!  the configuration refusal that comes before anything is opened,
//!  and the probe's record that a boot without one never passes.
//! Why:
//!  A sweep that took a guessed path or guessed a pool would attach another checkout's clones,
//!  and a host control may not open `/dev/zfs`,
//!  so what this host proves is the order:
//!  the configuration,
//!  then the probe's record and the checkout walk,
//!  and only then the device.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(SweepPlaces.installed().configuration).toBe('/etc/…/git-worktree-clone-mounts.jsonc');
//! ```

use super::{
    EventIdentity,
    SweepPlaces,
    run_at,
    run_at_with_the_step,
    the_active_budget_for_event,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::merge_pass::run_for_event;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_budget::{
    PassLimit,
    boot_time,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_budget_file::save_window;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_budget_record::charge;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::SweepsFolder;
use std::time::Duration;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::SLOT_IDENTITY_STORE_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::{
    RECORD_DIRECTORY,
    RESULT_NAME,
};
/// The writer every fixture of this crate hands its configuration to,
/// so the mode comes from the fixture rather than from the shell's mask.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::a_fixture_configuration_only_this_account_may_write::write_a_fixture_configuration_only_this_account_may_write;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::CONFIGURATION_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::{
    CHECKOUT_DATASET_KEY,
    CHECKOUT_KEY,
    CLONE_MOUNTS_KEY,
    PARENT_KEY,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::the_propagation_step_a_control_answers_tests::TheStepAControlAnswers;
use std::path::PathBuf;

/// One fixture folder of this control's own,
/// removed however the control ends.
struct Fixture {
    /// The folder.
    path: PathBuf,
}

impl Fixture {
    /// A fresh folder under this process's own temporary root.
    fn new(name: &str) -> Self {
        return Fixture {
            path: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture(
                format!("attaching-sweep-mode-{name}").as_str(),
            ),
        };
    }

    /// Write one configuration document and answer its path,
    /// with the mode the reader requires,
    /// and not with the one the shell's mask gives.
    fn configuration(
        &self,
        document: &str,
    ) -> PathBuf {
        let file: PathBuf = self.path.join("git-worktree-clone-mounts.jsonc");
        write_a_fixture_configuration_only_this_account_may_write(file.as_path(), document);
        return file;
    }
}

/// The installed places are the design's own four paths.
#[test]
fn the_installed_places_are_the_designs() {
    let places: SweepPlaces = SweepPlaces::installed();
    assert_eq!(places.configuration, PathBuf::from(CONFIGURATION_PATH));
    assert_eq!(places.store, PathBuf::from(SLOT_IDENTITY_STORE_PATH));
    assert_eq!(
        places.probe_record,
        PathBuf::from(RECORD_DIRECTORY).join(RESULT_NAME)
    );
    let fixture: PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("a-fixture-configuration");
    let handed: SweepPlaces = SweepPlaces::at(
        fixture.clone(),
        PathBuf::from("/fixture/store"),
        PathBuf::from("/fixture/record"),
    );
    assert_eq!(handed.configuration, fixture);
    assert_ne!(
        handed.store, places.store,
        "a control's store is never the installed one"
    );
}

/// What:
///  An invocation that names neither a pool nor a dataset runs its pass even when the idle budget is spent.
/// Why:
///  The ZED hook under its installed name started by hand carries no `ZEVENT_` names,
///  and holding every such sweep by the spent idle budget left a standing mount request unanswered for its whole deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const budget = theActiveBudgetForEvent(EventIdentity.of(undefined, undefined), bootTime);
/// expect(await runForEvent(spentFolder, budget, pass)).toBe(REPORT);
/// ```
#[test]
fn a_manual_sweep_naming_neither_pool_nor_dataset_runs_with_the_budget_spent() {
    const COST: Duration = Duration::from_millis(1);
    const LIMIT: PassLimit = PassLimit {
        allowance: COST,
        period: Duration::from_hours(1),
    };
    const REPORT: &str = "the sweep answered the standing mount request";
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("attaching-sweep-manual-unbudgeted");
    let folder: SweepsFolder =
        SweepsFolder::at(root.join("sweeps"), rustix::process::geteuid().as_raw());
    folder.prepare().expect("prepare the sweeps folder");
    let opened: Duration = boot_time().expect("read the boot clock");
    let window = charge(None, opened, COST, LIMIT.period);
    save_window(&folder, &window).expect("plant the spent window");
    let event: EventIdentity = EventIdentity::of(None, None);
    let budget = the_active_budget_for_event(&event, &boot_time);
    let report: Result<String, String> = run_for_event(&folder, budget.as_ref(), || {
        return Ok(String::from(REPORT));
    });
    let report: String = report.expect("a manual sweep is not held by the idle budget");
    assert!(report.contains(REPORT), "the pass ran: {report}");
}

/// What:
///  A run whose configuration is there and cannot be read answers the configuration's refusal,
///  naming the keys to write,
///  and opens nothing.
/// Why:
///  The configuration is the first thing a run reads,
///  so a host with a file nothing can read must learn what to write rather than
///  that a device failed.
///  The refusal is the unreadable file's rather than a finding's,
///  because a finding would depend on which datasets this machine has mounted.
#[test]
fn an_unreadable_configuration_is_refused_before_anything_is_opened() {
    let fixture: Fixture = Fixture::new("unreadable");
    let directory: PathBuf = fixture.path.join("a-directory.jsonc");
    std::fs::create_dir_all(directory.as_path()).expect("the fixture folder is made");
    let places: SweepPlaces = SweepPlaces::at(
        directory,
        fixture.path.join("store"),
        fixture.path.join("record"),
    );
    let Err(said): Result<String, String> = run_at(&places) else {
        panic!("a run with an unreadable configuration answered a report");
    };
    assert!(said.contains("could not be read"), "{said}");
    assert!(
        said.contains(&format!("{CLONE_MOUNTS_KEY}.{PARENT_KEY}")),
        "{said}"
    );
    assert!(
        said.contains(&format!("{CLONE_MOUNTS_KEY}.{CHECKOUT_KEY}")),
        "{said}"
    );
    assert!(
        !PathBuf::from(&places.store).exists(),
        "a refused run wrote no store"
    );
}

/// What:
///  A configuration that names both keys and a boot with no probe record is refused by the record,
///  before the device is opened.
/// Why:
///  No arm of a boot that never probed is evidence about this kernel,
///  so the run attaches nothing and says which mode writes the record.
#[test]
fn a_boot_with_no_probe_record_is_refused_before_the_device() {
    let fixture: Fixture = Fixture::new("no-record");
    let mut step: TheStepAControlAnswers = TheStepAControlAnswers::new("attaching-sweep-no-record");
    step.answers_a_private_mount();
    let document: String = format!(
        r#"{{ "{CLONE_MOUNTS_KEY}": {{ "{PARENT_KEY}": "zpcachyos/nosnap/clones", "{CHECKOUT_KEY}": "{}", "{CHECKOUT_DATASET_KEY}": "{}" }} }}"#,
        step.checkout.display(),
        step.dataset
    );
    let configuration: PathBuf = fixture.configuration(document.as_str());
    let places: SweepPlaces = SweepPlaces::at(
        configuration,
        fixture.path.join("store"),
        fixture.path.join("probe-record"),
    );
    let Err(said): Result<String, String> =
        run_at_with_the_step(&places, &step.the_step(), &EventIdentity::of(None, None))
    else {
        panic!("a run with no probe record answered a report");
    };
    assert!(
        said.contains("start probe"),
        "the refusal is the record's own: {said}"
    );
    assert!(said.contains("is not there"), "{said}");
    assert!(
        !PathBuf::from(&places.store).exists(),
        "a refused run wrote no store"
    );
}

/// What:
///  A checkout whose mount is shared reaches the propagation step before the run reads any clone's intent,
///  and the step's own line leads what the run reports.
/// Why:
///  The project made the gate's first act set the checkout private
///  (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`,
///  "V5:
///  the gate makes the checkout private first"),
///  and a clone mounted beneath a shared checkout is delivered to every other mount namespace,
///  so the step runs at the head of the run rather than beside the sweep.
///  The step is handed in,
///  so the control reads the mode's order without changing a mount.
#[test]
fn a_shared_checkout_reaches_the_propagation_step_before_any_clone_is_read() {
    let mut step: TheStepAControlAnswers =
        TheStepAControlAnswers::new("attaching-sweep-shared-propagation");
    step.answers_a_private_mount();
    let fixture: Fixture = Fixture::new("shared-propagation");
    let document: String = format!(
        r#"{{ "{CLONE_MOUNTS_KEY}": {{ "{PARENT_KEY}": "zpcachyos/nosnap/clones", "{CHECKOUT_KEY}": "{}", "{CHECKOUT_DATASET_KEY}": "{}" }} }}"#,
        step.checkout.display(),
        step.dataset
    );
    let configuration: PathBuf = fixture.configuration(document.as_str());
    let places: SweepPlaces = SweepPlaces::at(
        configuration,
        fixture.path.join("store"),
        fixture.path.join("probe-record"),
    );
    let Err(said): Result<String, String> =
        run_at_with_the_step(&places, &step.the_step(), &EventIdentity::of(None, None))
    else {
        panic!("a run that reached this boot's probe record answered a report");
    };
    assert!(
        said.starts_with("checkout propagation: applied"),
        "the step's own line leads the run's answer: {said}"
    );
    assert_eq!(
        step.what_the_step_reached(),
        vec!["open", "read", "table", "set", "read"],
        "the step ran its whole order before anything else"
    );
    assert!(
        said.contains("start probe"),
        "the run then refused on this boot's probe record, so no clone was read: {said}"
    );
    assert!(
        !PathBuf::from(&places.store).exists(),
        "no clone's record was read or written"
    );
}
