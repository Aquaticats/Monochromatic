//! What:
//!  Controls of the rule for a command in the folder of an unmounted clone,
//!  shown with stand-ins for the mount,
//!  the claim and the chdir.
//! Why:
//!  The guest arm proves the real mount;
//!  these controls prove every branch of the decision without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standingAtAnUnmountedClone(...)).toEqual({ kind: 'usual' });
//! ```

use super::{
    UnmountedCloneSeams,
    standing_at_an_unmounted_clone,
};
use super::super::unfinished_add_recovery_slots::Standing;
use crate::converting_the_main_checkout::single_owner_claim::BusyOwner;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// One stand-in script for the mount,
/// the claim,
/// the request and the chdir.
struct StandIn {
    device_before: Option<u64>,
    device_after: Option<u64>,
    cwd_on_mounted_device: bool,
    owner: Option<BusyOwner>,
    plan_refusal: bool,
    request_fails: bool,
    enter_fails: bool,
    requested: Rc<RefCell<bool>>,
    entered: Rc<RefCell<Option<PathBuf>>>,
}

impl UnmountedCloneSeams for StandIn {
    fn mount_device(
        &self,
        _slot_path: &Path,
        _clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        return Ok(if *self.requested.borrow() {
            self.device_after
        } else {
            self.device_before
        });
    }

    fn process_is_in_mounted_tree(
        &self,
        _process_start: &Path,
        _mounted_device: u64,
    ) -> Result<bool, String> {
        return Ok(self.cwd_on_mounted_device);
    }

    fn live_owner(
        &self,
        _common_dir: &Path,
        _slot: &str,
    ) -> Result<Option<BusyOwner>, String> {
        return Ok(self.owner.clone());
    }

    fn take_out_a_standing_plan(
        &self,
        _common_dir: &Path,
        _slot: &str,
        _record: &BindingRecord,
    ) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::PlanWithoutLoss, String>{
        if self.plan_refusal {
            return Err(String::from("a destruction plan records a loss and stays"));
        }
        return Ok(crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::PlanWithoutLoss::Absent);
    }

    fn request_mount_back(
        &self,
        _common_dir: &Path,
        _record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<(), String> {
        *self.requested.borrow_mut() = true;
        if self.request_fails {
            return Err(String::from("the handler refused the mount"));
        }
        return Ok(());
    }

    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String> {
        *self.entered.borrow_mut() = Some(process_start.to_path_buf());
        if self.enter_fails {
            return Err(String::from("the folder is hidden"));
        }
        return Ok(());
    }
}

/// One fixture record and its paths.
fn a_case(name: &str) -> (PathBuf, PathBuf, PathBuf, BindingRecord) {
    let root: PathBuf = fixture(format!("unmounted-clone-rule-{name}").as_str());
    let common: PathBuf = root.join(".git");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let record: BindingRecord = record_naming(
        Phase::Filled,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    return (common, slot, root, record);
}

/// A mounted clone runs as usual,
/// and asks for nothing.
#[test]
fn a_mounted_clone_runs_as_usual_and_asks_for_nothing() {
    let (common, slot, root, record) = a_case("mounted");
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: Some(7),
        device_after: Some(7),

        cwd_on_mounted_device: true,
        owner: None,
        plan_refusal: false,
        request_fails: false,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(!*requested.borrow(), "a mounted clone asks for no mount");
    assert!(
        entered.borrow().is_none(),
        "a mounted clone moves no folder"
    );
    remove(root.as_path());
}

/// An unmounted clone with a live removal refuses at once,
/// without asking for a mount.
#[test]
fn an_unmounted_clone_beside_a_live_removal_is_refused_in_one_line() {
    let (common, slot, root, record) = a_case("live");
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: None,
        device_after: None,

        cwd_on_mounted_device: true,
        plan_refusal: false,
        owner: Some(BusyOwner {
            pid: 77,
            path: common.join("topic.claim.1"),
            forced_act_since: None,
        }),
        request_fails: false,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("an unmounted clone beside a live removal must be refused");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("is not mounted"), "{line}");
    assert!(line.contains("no file is lost"), "{line}");
    assert!(line.contains("process 77"), "{line}");
    assert!(line.contains("Type the same command again"), "{line}");
    assert!(line.contains("doctor"), "{line}");
    assert!(line.contains("cancel-worktree-removal"), "{line}");
    assert!(
        !*requested.borrow(),
        "a live removal sends no mount request"
    );
    remove(root.as_path());
}

/// An unmounted clone with no live removal asks for the mount back,
/// waits for it,
/// and enters the mounted worktree when the folder lies in the slot.
#[test]
fn an_unmounted_clone_asks_for_the_mount_and_enters_the_mounted_folder() {
    let (common, slot, root, record) = a_case("mounts");
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: None,
        device_after: Some(7),

        cwd_on_mounted_device: true,
        owner: None,
        plan_refusal: false,
        request_fails: false,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(*requested.borrow(), "the clone asked for its mount back");
    assert_eq!(
        entered.borrow().as_deref(),
        Some(slot.as_path()),
        "the command enters the mounted folder"
    );
    remove(root.as_path());
}

/// A command whose working folder is outside the slot does not change folder.
#[test]
fn a_command_outside_the_slot_asks_for_the_mount_and_stays_where_it_is() {
    let (common, slot, root, record) = a_case("outside");
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: None,
        device_after: Some(7),

        cwd_on_mounted_device: true,
        owner: None,
        plan_refusal: false,
        request_fails: false,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(root.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(*requested.borrow(), "the clone asked for its mount back");
    assert!(
        entered.borrow().is_none(),
        "a folder outside the slot stays"
    );
    remove(root.as_path());
}

/// A mount that cannot come back within the bound is refused in one line,
/// and the command runs nowhere.
#[test]
fn a_mount_that_does_not_come_back_is_refused_in_one_line() {
    let (common, slot, root, record) = a_case("refused");
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: None,
        device_after: None,

        cwd_on_mounted_device: true,
        owner: None,
        plan_refusal: false,
        request_fails: true,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("a failed mount request must be refused");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("is not mounted"), "{line}");
    assert!(line.contains("no file is lost"), "{line}");
    assert!(line.contains("Type the same command again"), "{line}");
    assert!(entered.borrow().is_none(), "no folder is entered");
    remove(root.as_path());
}

/// A plan that cannot be taken out of effect refuses the mount back without asking for it.
#[test]
fn a_plan_that_records_a_loss_refuses_the_mount_back() {
    let (common, slot, root, record) = a_case(plan - loss);
    let requested = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    let seams: StandIn = StandIn {
        device_before: None,
        device_after: Some(7),
        cwd_on_mounted_device: true,
        owner: None,
        plan_refusal: true,
        request_fails: false,
        enter_fails: false,
        requested: Rc::clone(&requested),
        entered: Rc::clone(&entered),
    };
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("a plan that records a loss refuses the mount back");
    };
    assert!(line.contains("a destruction plan records a loss"), "{line}");
    assert!(!*requested.borrow(), "no mount is requested");
    remove(root.as_path());
}

/// A worktree listing keeps its own route and is never stopped by this rule.
#[test]
fn a_worktree_listing_keeps_its_own_route() {
    let (common, slot, root, record) = a_case("list");
    let standing: Standing =
        super::super::refusing_a_command_in_the_folder_of_an_unfinished_add::standing_of_a_slot(
            common.as_path(),
            "topic",
            &record,
            slot.as_path(),
            true,
            Some(slot.as_path()),
        );
    assert_eq!(standing, Standing::Usual);
    remove(root.as_path());
}
