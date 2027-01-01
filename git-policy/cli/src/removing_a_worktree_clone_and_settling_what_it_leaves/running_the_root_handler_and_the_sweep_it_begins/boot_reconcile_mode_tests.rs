//! What:
//!  Controls of the boot reconciliation:
//!  the places it reads,
//!  and that a boot whose probe record is not there publishes no readiness and attaches nothing.
//! Why:
//!  The mode's first job is its own checks,
//!  and a readiness record published instead of a failed prerequisite would promise a route the boot does not have,
//!  which is what a host control can prove without a device or `/run`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(ReconcilePlaces.installed().store).toBe('/var/lib/…/git-worktree-clone-slot-identities');
//! ```

use super::{
    ReconcilePlaces,
    SweepsFolder,
    before_boot_enumeration,
    run_at_with_the_step,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_mark::{
    the_waiting_request_mark_is_there,
    write_the_mark,
    write_the_waiting_request_mark,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    ClaimAnswer,
    MarkReading,
    take_the_run_claim,
    the_mark_is_there,
};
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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    READINESS_NAME,
    ReadinessFile,
};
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
            path: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
                format!("boot-reconcile-mode-{name}").as_str(),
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

/// The installed places are the design's own three paths.
#[test]
fn the_installed_places_are_the_designs() {
    let places: ReconcilePlaces = ReconcilePlaces::installed();
    assert_eq!(places.configuration, PathBuf::from(CONFIGURATION_PATH));
    assert_eq!(places.store, PathBuf::from(SLOT_IDENTITY_STORE_PATH));
    assert_eq!(
        places.probe_record,
        PathBuf::from(RECORD_DIRECTORY).join(RESULT_NAME)
    );
}

/// What:
///  A boot whose probe record is not there is refused,
///  and no readiness record is written for it.
/// Why:
///  A readiness record published instead of a failed prerequisite would promise
///  a boot whose clones were never reconciled,
///  and the design's order is the checks,
///  the sweep,
///  then readiness.
#[test]
fn a_boot_with_no_probe_record_publishes_no_readiness() {
    let fixture: Fixture = Fixture::new("no-record");
    let mut step: TheStepAControlAnswers = TheStepAControlAnswers::new("boot-reconcile-no-record");
    step.answers_a_private_mount();
    let document: String = format!(
        r#"{{ "{CLONE_MOUNTS_KEY}": {{ "{PARENT_KEY}": "zpcachyos/nosnap/clones", "{CHECKOUT_KEY}": "{}", "{CHECKOUT_DATASET_KEY}": "{}" }} }}"#,
        step.checkout.display(),
        step.dataset
    );
    let configuration: PathBuf = fixture.configuration(document.as_str());
    let places: ReconcilePlaces = ReconcilePlaces::at(
        configuration,
        fixture.path.join("store"),
        fixture.path.join("probe-record"),
    );
    let readiness: ReadinessFile = ReadinessFile::at(fixture.path.join("readiness"), 0);
    let Err(said): Result<String, String> =
        run_at_with_the_step(&places, &readiness, &step.the_step())
    else {
        panic!("a boot with no probe record answered a report");
    };
    assert!(
        said.contains("start probe"),
        "the refusal is the record's own: {said}"
    );
    assert!(
        said.contains("Nothing was enumerated"),
        "the refusal says nothing acted: {said}"
    );
    assert!(
        !readiness.directory().join(READINESS_NAME).exists(),
        "no readiness record was published for a boot that failed its checks"
    );
    assert!(
        !PathBuf::from(&places.store).exists(),
        "a refused boot wrote no store"
    );
}

/// What:
///  A propagation step that refuses stops the boot reconciliation at once:
///  the run answers the step's own sentence,
///  asks the step for its first act and nothing else,
///  publishes no readiness for this boot,
///  and writes no store.
/// Why:
///  A step that refused is a failed prerequisite,
///  and a readiness record published instead of it would promise a route the boot does not have
///  (`doc/decision/cli-git-zfs-checkout-propagation-repair.md`,
///  "Who may set the propagation when no person is present").
///  The step is handed in,
///  so the control reads the mode's order without changing a mount.
#[test]
fn a_refused_propagation_step_publishes_no_readiness() {
    let mut step: TheStepAControlAnswers =
        TheStepAControlAnswers::new("boot-reconcile-refused-propagation");
    step.refuses_the_open(libc::EACCES);
    let fixture: Fixture = Fixture::new("refused-propagation");
    let document: String = format!(
        r#"{{ "{CLONE_MOUNTS_KEY}": {{ "{PARENT_KEY}": "zpcachyos/nosnap/clones", "{CHECKOUT_KEY}": "{}", "{CHECKOUT_DATASET_KEY}": "{}" }} }}"#,
        step.checkout.display(),
        step.dataset
    );
    let configuration: PathBuf = fixture.configuration(document.as_str());
    let places: ReconcilePlaces = ReconcilePlaces::at(
        configuration,
        fixture.path.join("store"),
        fixture.path.join("probe-record"),
    );
    let readiness: ReadinessFile = ReadinessFile::at(fixture.path.join("readiness"), 0);
    let Err(said): Result<String, String> =
        run_at_with_the_step(&places, &readiness, &step.the_step())
    else {
        panic!("a boot whose propagation step refused answered a report");
    };
    assert!(
        said.contains("checkout propagation"),
        "the answer is the step's own: {said}"
    );
    assert!(
        said.contains("open"),
        "the answer names the act that refused: {said}"
    );
    assert_eq!(
        step.what_the_step_reached(),
        vec!["open"],
        "the run asked the step for its first act and nothing else"
    );
    assert!(
        !readiness.directory().join(READINESS_NAME).exists(),
        "no readiness record was published for a boot whose step refused"
    );
    assert!(
        !PathBuf::from(&places.store).exists(),
        "a refused boot wrote no store"
    );
}

/// A boot that can enumerate covers the outstanding mark even while a ZED pass holds its claim.
#[test]
fn readiness_clears_a_mark_without_taking_the_event_claim() {
    let fixture: Fixture = Fixture::new("readiness-and-event");
    let folder: SweepsFolder = SweepsFolder::at(
        fixture.path.join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    let ClaimAnswer::Held(held) = take_the_run_claim(&folder) else {
        panic!("the event could not take its claim");
    };
    write_the_waiting_request_mark(&folder).expect("waiting request for another sweep");
    write_the_mark(&folder).expect("mark for another sweep");
    let opening: &str = "the checkout is private";
    assert_eq!(
        before_boot_enumeration(&folder, String::from(opening)),
        opening
    );
    assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        MarkReading::Absent
    );
    assert!(held.path().is_file());
    held.release().expect("the event still owns its claim");
}

/// A broken folder cannot hold back readiness or let it remove a mark from somewhere else.
#[test]
fn readiness_reports_an_unusable_folder_and_leaves_the_mark_alone() {
    let fixture: Fixture = Fixture::new("unsafe-marks-folder");
    let target: SweepsFolder = SweepsFolder::at(
        fixture.path.join("target"),
        rustix::process::geteuid().as_raw(),
    );
    target.prepare().expect("make the target");
    write_the_mark(&target).expect("the other folder has a mark");
    let link: SweepsFolder = SweepsFolder::at(
        fixture.path.join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    std::os::unix::fs::symlink(target.directory(), link.directory()).expect("substituted folder");
    let report: String = before_boot_enumeration(&link, String::from("private checkout"));
    assert!(report.starts_with("private checkout"), "{report}");
    assert!(report.contains("cannot be used"), "{report}");
    assert!(target.pass_mark_path().is_file());
}

/// Failure to remove the mark is reported before the pass continues.
#[test]
fn readiness_reports_a_mark_that_cannot_be_removed() {
    let fixture: Fixture = Fixture::new("mark-is-a-directory");
    let folder: SweepsFolder = SweepsFolder::at(
        fixture.path.join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    folder.prepare().expect("make the folder");
    std::fs::create_dir(folder.pass_mark_path()).expect("substituted mark");
    let report: String = before_boot_enumeration(&folder, String::from("private checkout"));
    assert!(report.contains("could not be removed"), "{report}");
    assert!(folder.pass_mark_path().is_dir());
}
