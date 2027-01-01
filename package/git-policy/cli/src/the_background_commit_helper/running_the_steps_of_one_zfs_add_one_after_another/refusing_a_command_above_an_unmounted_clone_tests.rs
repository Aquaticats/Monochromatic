//! What:
//!  Controls of the rule for a command in the folder of an unmounted clone,
//!  shown with stand-ins for the mount,
//!  the claim,
//!  the request and the chdir.
//! Why:
//!  The guest arm proves the real mount;
//!  these controls prove every branch of the decision without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standingAtAnUnmountedClone(...)).toEqual({ kind: 'usual' });
//! ```

use super::{
    standing_at_an_unmounted_clone,
    standing_at_an_unmounted_clone_with_clock,
};
use super::super::confirming_the_mount_of_a_command_above_an_unmounted_clone::{
    MountBack,
    MountWaitClock,
    UnmountedCloneSeams,
};
use super::super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::LiveTheUnmountedClone;
use super::super::unfinished_add_recovery_slots::Standing;
use crate::converting_the_main_checkout::single_owner_claim::BusyOwner;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::REQUESTS_FOLDER_NAME;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    claim_prefix,
    home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CancelInvocation,
    parse_cancel_arguments,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    the_words,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::time::Duration;

/// One stand-in script for the mount,
/// the claim,
/// the request and the chdir.
struct StandIn {
    device_before: Option<u64>,
    device_after: Option<u64>,
    cwd_on_mounted_device: bool,
    claim_owner: Option<BusyOwner>,
    request_fails: bool,
    owner_is_removal: bool,
    files: Option<(Vec<OsString>, bool)>,
    enter_fails: bool,
    mount_script: RefCell<VecDeque<Result<Option<u64>, String>>>,
    confirm_script: RefCell<VecDeque<Result<Option<u64>, String>>>,
    request_script: RefCell<VecDeque<MountBack>>,
    waiting_notes: Rc<RefCell<Vec<String>>>,
    requested: Rc<RefCell<bool>>,
    waited: Rc<RefCell<bool>>,
    entered: Rc<RefCell<Option<PathBuf>>>,
}

impl UnmountedCloneSeams for StandIn {
    fn mount_device(
        &self,
        _slot_path: &Path,
        _clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        if let Some(next) = self.mount_script.borrow_mut().pop_front() {
            return next;
        }
        return Ok(if *self.requested.borrow() {
            self.device_after
        } else {
            self.device_before
        });
    }

    fn confirm_mount_device(
        &self,
        _slot_path: &Path,
        _clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        if let Some(next) = self.confirm_script.borrow_mut().pop_front() {
            return next;
        }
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

    fn request_mount_back(
        &self,
        _common_dir: &Path,
        _slot: &str,
        _record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<MountBack, String> {
        if let Some(next) = self.request_script.borrow_mut().pop_front() {
            match &next {
                MountBack::Mounted | MountBack::Failed(_) => {
                    *self.requested.borrow_mut() = true;
                }
                MountBack::ClaimHeldByAnother(_) => {
                    *self.waited.borrow_mut() = true;
                }
                MountBack::RemovedWhileWaiting => {}
                MountBack::Unreadable(_) => {}
            }
            return Ok(next);
        }
        if let Some(owner) = &self.claim_owner {
            *self.waited.borrow_mut() = true;
            return Ok(MountBack::ClaimHeldByAnother(owner.clone()));
        }
        *self.requested.borrow_mut() = true;
        if self.request_fails {
            return Ok(MountBack::Failed(String::from(
                "the handler refused the mount",
            )));
        }
        return Ok(MountBack::Mounted);
    }

    fn note_waiting(
        &self,
        line: &str,
    ) {
        self.waiting_notes.borrow_mut().push(String::from(line));
    }

    fn holder_is_a_removal(
        &self,
        _common_dir: &Path,
        _record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<bool, String> {
        return Ok(self.owner_is_removal);
    }

    fn files_besides_git(
        &self,
        _slot_path: &Path,
    ) -> Result<Option<(Vec<OsString>, bool)>, String> {
        return Ok(self.files.clone());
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

/// A stand-in with the ordinary defaults.
fn a_stand_in(
    device_before: Option<u64>,
    device_after: Option<u64>,
) -> (
    StandIn,
    Rc<RefCell<bool>>,
    Rc<RefCell<bool>>,
    Rc<RefCell<Option<PathBuf>>>,
) {
    let requested = Rc::new(RefCell::new(false));
    let waited = Rc::new(RefCell::new(false));
    let entered = Rc::new(RefCell::new(None));
    return (
        StandIn {
            device_before,
            device_after,
            cwd_on_mounted_device: true,
            claim_owner: None,
            request_fails: false,
            owner_is_removal: false,
            files: None,
            enter_fails: false,
            mount_script: RefCell::new(VecDeque::new()),
            confirm_script: RefCell::new(VecDeque::new()),
            request_script: RefCell::new(VecDeque::new()),
            waiting_notes: Rc::new(RefCell::new(Vec::new())),
            requested: Rc::clone(&requested),
            waited: Rc::clone(&waited),
            entered: Rc::clone(&entered),
        },
        requested,
        waited,
        entered,
    );
}

/// A clock a control advances without sleeping.
struct FakeClock {
    now: RefCell<Duration>,
    step: Duration,
    sleeps: RefCell<usize>,
}

impl FakeClock {
    fn stepping(step: Duration) -> FakeClock {
        return FakeClock {
            now: RefCell::new(Duration::ZERO),
            step,
            sleeps: RefCell::new(0),
        };
    }
}

impl MountWaitClock for FakeClock {
    fn now(&self) -> Duration {
        return *self.now.borrow();
    }

    fn sleep(
        &self,
        _duration: Duration,
    ) {
        *self.now.borrow_mut() += self.step;
        *self.sleeps.borrow_mut() += 1;
    }
}

/// Feed the cancel command a printed line shows to the real parser.
fn assert_cancel_command_parses_to_slot(
    line: &str,
    slot: &str,
) {
    let command: String = command_of(
        line,
        "git monochromatic-git-policy-cli cancel-worktree-removal ",
    );
    let words: Vec<Vec<u8>> =
        the_words(command.as_str()).expect("the printed command reads as shell words");
    let arguments: Vec<OsString> = words.into_iter().skip(3).map(OsString::from_vec).collect();
    match parse_cancel_arguments(arguments.as_slice()) {
        Ok(CancelInvocation::Cancel(request)) => assert_eq!(request.slot, slot, "{line}"),
        other => panic!("the printed cancel command {command:?} did not parse: {other:?}"),
    }
}

/// A mounted clone runs as usual,
/// and asks for nothing.
#[test]
fn a_mounted_clone_runs_as_usual_and_asks_for_nothing() {
    let (common, slot, root, record) = a_case("mounted");
    let (seams, requested, waited, entered) = a_stand_in(Some(7), Some(7));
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
    assert!(!*waited.borrow(), "a mounted clone waits for nothing");
    assert!(
        entered.borrow().is_none(),
        "a mounted clone moves no folder"
    );
    remove(root.as_path());
}

/// A shell still standing in the bare folder enters the mounted tree on its next command.
#[test]
fn a_mounted_clone_beside_a_shell_in_the_bare_folder_enters_the_mounted_folder() {
    let (common, slot, root, record) = a_case("mounted-bare-shell");
    let (mut seams, requested, _waited, entered) = a_stand_in(Some(7), Some(7));
    seams.cwd_on_mounted_device = false;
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
    assert_eq!(
        entered.borrow().as_deref(),
        Some(slot.as_path()),
        "the shell enters the mounted folder"
    );
    remove(root.as_path());
}

/// An unmounted clone beside a live removal refuses in one line and writes no mount request.
#[test]
fn an_unmounted_clone_beside_a_live_removal_is_refused_in_one_line() {
    let (common, slot, root, record) = a_case("live");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.claim_owner = Some(BusyOwner {
        pid: 77,
        path: common.join("topic.claim.1"),
        forced_act_since: None,
    });
    seams.owner_is_removal = true;
    let clock = FakeClock::stepping(Duration::from_secs(1));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone_with_clock(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
        &clock,
    ) else {
        panic!("an unmounted clone beside a live removal must be refused");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("is not mounted"), "{line}");
    assert!(line.contains("no file is lost"), "{line}");
    assert!(line.contains("process 77"), "{line}");
    assert!(line.contains("destruction plan"), "{line}");
    assert!(!line.contains("A live removal"), "{line}");
    assert_cancel_command_parses_to_slot(line.as_str(), "topic");
    assert!(line.contains("Type the same command again"), "{line}");
    assert!(line.contains("doctor"), "{line}");
    assert!(line.contains("cancel-worktree-removal"), "{line}");
    assert!(
        !*requested.borrow(),
        "a live removal's claim is not overwritten by a mount request"
    );
    assert!(*waited.borrow(), "the command waits for the mount");
    assert_eq!(
        *clock.sleeps.borrow(),
        1,
        "the refusal comes at the second look, one second after the first"
    );
    assert_eq!(*clock.now.borrow(), Duration::from_secs(1));
    assert!(entered.borrow().is_none());
    remove(root.as_path());
}

/// Two commands at once:
/// the one that finds the claim held waits for the mount,
/// writes no request of its own,
/// and goes on once the clone is mounted.
#[test]
fn a_command_beside_another_command_asking_for_the_mount_waits_and_goes_on() {
    let (common, slot, root, record) = a_case("two-commands");
    let (mut seams, requested, waited, entered) = a_stand_in(None, Some(7));
    seams.cwd_on_mounted_device = false;
    seams.claim_owner = Some(BusyOwner {
        pid: 88,
        path: common.join("topic.claim.1"),
        forced_act_since: None,
    });
    seams.mount_script = RefCell::new(VecDeque::from([Ok(None), Ok(None), Ok(Some(7))]));
    let clock = FakeClock::stepping(Duration::from_secs(1));
    let standing: Standing = standing_at_an_unmounted_clone_with_clock(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
        &clock,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(
        !*requested.borrow(),
        "the second command writes no second mount request"
    );
    assert!(*waited.borrow(), "the second command waits for the mount");
    assert_eq!(
        entered.borrow().as_deref(),
        Some(slot.as_path()),
        "the shell enters the mounted folder"
    );
    remove(root.as_path());
}

/// An unmounted clone with no holder asks for the mount back,
/// waits for it,
/// and enters the mounted worktree when the folder lies in the slot.
#[test]
fn an_unmounted_clone_asks_for_the_mount_and_enters_the_mounted_folder() {
    let (common, slot, root, record) = a_case("mounts");
    let (mut seams, requested, _waited, entered) = a_stand_in(None, Some(7));
    seams.cwd_on_mounted_device = false;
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
    let (seams, requested, _waited, entered) = a_stand_in(None, Some(7));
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
    let (mut seams, requested, _waited, entered) = a_stand_in(None, None);
    seams.request_fails = true;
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
    assert!(*requested.borrow());
    assert!(entered.borrow().is_none(), "no folder is entered");
    remove(root.as_path());
}

/// Files in the bare folder below the mount refuse with their names,
/// say none is lost,
/// and name cancel-worktree-removal to move them aside whole.
#[test]
fn files_in_the_bare_folder_are_named_with_the_command_that_moves_them_aside() {
    let (common, slot, root, record) = a_case("files");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.files = Some((vec![OsString::from("draft.txt")], false));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("files in the bare folder must be refused");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("below the mount"), "{line}");
    assert!(line.contains("draft.txt"), "{line}");
    assert!(line.contains("no file is lost"), "{line}");
    assert!(
        line.contains("git monochromatic-git-policy-cli cancel-worktree-removal -- "),
        "{line}"
    );
    assert!(
        line.contains("moves those files aside whole and mount"),
        "{line}"
    );
    assert_cancel_command_parses_to_slot(line.as_str(), "topic");
    assert!(!*requested.borrow(), "no mount request is written");
    assert!(!*waited.borrow(), "nothing is waited for");
    assert!(entered.borrow().is_none());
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

/// A root refusal comes back at once with its step and reason,
/// measured with the seam clock.
#[test]
fn a_refusal_from_the_root_handler_comes_back_with_its_reason_without_the_wait() {
    let (common, slot, root, record) = a_case("root-refusal");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.request_script = RefCell::new(VecDeque::from([MountBack::Failed(String::from(
        "the handler refused at the step slot-entries because the folder is not empty",
    ))]));
    let clock = FakeClock::stepping(Duration::from_secs(1));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone_with_clock(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
        &clock,
    ) else {
        panic!("a root refusal must be refused");
    };
    assert!(
        line.contains("slot-entries because the folder is not empty"),
        "{line}"
    );
    assert!(line.contains("no file is lost"), "{line}");
    assert!(*requested.borrow(), "the request was made");
    assert!(!*waited.borrow());
    assert_eq!(*clock.sleeps.borrow(), 0, "the refusal waits for nothing");
    assert_eq!(*clock.now.borrow(), Duration::ZERO);
    assert!(entered.borrow().is_none());
    remove(root.as_path());
}

/// A claim holder that ends hands the slot over at the next look.
#[test]
fn a_claim_holder_that_ends_hands_the_slot_over() {
    let (common, slot, root, record) = a_case("holder-ends");
    let (mut seams, requested, waited, entered) = a_stand_in(None, Some(7));
    seams.cwd_on_mounted_device = false;
    let owner = BusyOwner {
        pid: 88,
        path: common.join("topic.claim.1"),
        forced_act_since: None,
    };
    seams.request_script = RefCell::new(VecDeque::from([
        MountBack::ClaimHeldByAnother(owner),
        MountBack::Mounted,
    ]));
    seams.mount_script = RefCell::new(VecDeque::from([Ok(None), Ok(None), Ok(Some(7))]));
    let clock = FakeClock::stepping(Duration::from_secs(1));
    let standing: Standing = standing_at_an_unmounted_clone_with_clock(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
        &clock,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(
        *requested.borrow(),
        "the command takes the free claim and asks for itself"
    );
    assert!(*waited.borrow(), "the first look waits for the holder");
    assert_eq!(
        *clock.sleeps.borrow(),
        0,
        "the next look takes the free claim before any pause"
    );
    assert_eq!(
        entered.borrow().as_deref(),
        Some(slot.as_path()),
        "the shell enters the mounted folder"
    );
    remove(root.as_path());
}

/// After a few seconds the wait prints one line saying what it waits for.
#[test]
fn a_wait_after_a_few_seconds_says_what_it_waits_for() {
    let (common, slot, root, record) = a_case("wait-words");
    let (mut seams, _requested, _waited, _entered) = a_stand_in(None, Some(7));
    seams.claim_owner = Some(BusyOwner {
        pid: 88,
        path: common.join("topic.claim.1"),
        forced_act_since: None,
    });
    seams.mount_script = RefCell::new(VecDeque::from([
        Ok(None),
        Ok(None),
        Ok(None),
        Ok(None),
        Ok(None),
        Ok(None),
        Ok(None),
        Ok(Some(7)),
    ]));
    let clock = FakeClock::stepping(Duration::from_secs(1));
    let standing: Standing = standing_at_an_unmounted_clone_with_clock(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
        &clock,
    );
    assert_eq!(standing, Standing::Usual);
    assert_eq!(
        *clock.sleeps.borrow(),
        6,
        "the wait reaches five seconds and then the mount appears"
    );
    let notes = seams.waiting_notes.borrow();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("waits until the worktree"), "{notes:?}");
    assert!(notes[0].contains("process 88"), "{notes:?}");
    remove(root.as_path());
}

/// A mount that lands between the first look and the listing answers as usual.
#[test]
fn a_mount_landing_between_the_look_and_the_listing_runs_as_usual() {
    let (common, slot, root, record) = a_case("mount-between-look-and-list");
    let (mut seams, requested, waited, entered) = a_stand_in(None, Some(7));
    seams.cwd_on_mounted_device = false;
    seams.files = Some((vec![OsString::from("plain.txt")], false));
    seams.mount_script = RefCell::new(VecDeque::from([Ok(None), Ok(Some(7))]));
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(!*requested.borrow(), "the mount needs no request");
    assert!(!*waited.borrow());
    assert_eq!(
        entered.borrow().as_deref(),
        Some(slot.as_path()),
        "the shell enters the mounted folder"
    );
    remove(root.as_path());
}

/// A binding record gone or naming another clone when the claim is held refuses in one line.
#[test]
fn a_removed_worktree_during_the_wait_is_refused_in_one_line() {
    let (common, slot, root, record) = a_case("removed-while-wait");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.request_script = RefCell::new(VecDeque::from([MountBack::RemovedWhileWaiting]));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("a removed worktree must be refused");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("removed while the command waited"), "{line}");
    assert!(!*requested.borrow(), "no mount request was made");
    assert!(!*waited.borrow());
    assert!(entered.borrow().is_none());
    remove(root.as_path());
}

/// The live request reads the binding record again once the claim is held and finds it gone.
#[test]
fn a_live_mount_request_reports_the_record_gone_without_a_request_record() {
    let (common, slot, root, record) = a_case("live-record-gone");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the claim folder");
    let live: LiveTheUnmountedClone = LiveTheUnmountedClone;
    let answer: MountBack = <LiveTheUnmountedClone as UnmountedCloneSeams>::request_mount_back(
        &live,
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
    )
    .expect("the missing record is an answer");
    assert!(
        matches!(answer, MountBack::RemovedWhileWaiting),
        "the record is gone after the claim: {answer:?}"
    );
    assert!(
        !common.join(REQUESTS_FOLDER_NAME).exists(),
        "no request record was left"
    );
    let after: crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome =
        crate::converting_the_main_checkout::single_owner_claim::take_claim(
            home.as_path(),
            claim_prefix("topic").as_os_str(),
        )
        .expect("the claim can be taken after the answer");
    let _claim = match after {
        crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim) => claim,
        other => panic!("the claim was released: {other:?}"),
    };
    remove(root.as_path());
}

/// The live request reads the binding record again once the claim is held and finds another clone.
#[test]
fn a_live_mount_request_reports_another_clone_without_a_request_record() {
    let (common, slot, root, record) = a_case("live-record-other");
    let mut other: BindingRecord = record.clone();
    other.clone_dataset = String::from("tank/monochromatic-git-worktree-clone-datasets/two");
    publish_under(common.as_path(), &other, "topic");
    let home: PathBuf = home_folder(common.as_path());
    assert!(
        home.join(binding_name("topic")).is_file(),
        "the other clone's record is filed"
    );
    let live: LiveTheUnmountedClone = LiveTheUnmountedClone;
    let answer: MountBack = <LiveTheUnmountedClone as UnmountedCloneSeams>::request_mount_back(
        &live,
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
    )
    .expect("another clone's record is an answer");
    assert!(
        matches!(answer, MountBack::RemovedWhileWaiting),
        "the record names another clone: {answer:?}"
    );
    assert!(
        !common.join(REQUESTS_FOLDER_NAME).exists(),
        "no request record was left"
    );
    remove(root.as_path());
}

/// The live request takes the slot's claim and reports a busy owner without writing a request.
#[test]
fn the_live_mount_request_reports_a_held_claim_without_writing() {
    let (common, slot, root, record) = a_case("live-claim");
    let home = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the claim folder");
    let held = crate::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix("topic").as_os_str(),
    )
    .expect("the claim can be taken");
    let _claim = match held {
        crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim) => claim,
        other => panic!("the fixture claim is held: {other:?}"),
    };
    let live = LiveTheUnmountedClone;
    let answer = <LiveTheUnmountedClone as UnmountedCloneSeams>::request_mount_back(
        &live,
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
    )
    .expect("a held claim is an answer");
    match answer {
        MountBack::ClaimHeldByAnother(owner) => {
            assert_eq!(owner.pid, i64::from(std::process::id()));
        }
        other => panic!("a held claim must not be overwritten: {other:?}"),
    }
    remove(root.as_path());
}

/// A first reading that says not mounted is confirmed by the independent reading,
/// which finds the clone mounted,
/// so the command runs without asking for a mount.
#[test]
fn a_not_mounted_reading_is_confirmed_by_a_mounted_independent_reading() {
    let (common, slot, root, record) = a_case("confirm-mounted");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.cwd_on_mounted_device = false;
    seams.mount_script = RefCell::new(VecDeque::from([Ok(None)]));
    seams.confirm_script = RefCell::new(VecDeque::from([Ok(Some(7))]));
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(!*requested.borrow(), "the mounted clone asks for no mount");
    assert!(!*waited.borrow(), "the mounted clone waits for nothing");
    assert_eq!(entered.borrow().as_deref(), Some(slot.as_path()));
    remove(root.as_path());
}

/// A failed first reading is never the answer not mounted:
/// the independent reading finds the clone mounted and the command runs.
#[test]
fn a_failed_reading_is_confirmed_mounted_by_the_independent_reading() {
    let (common, slot, root, record) = a_case("failed-then-mounted");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.cwd_on_mounted_device = false;
    seams.mount_script = RefCell::new(VecDeque::from([Err(String::from(
        "the mount table omitted the clone's mount",
    ))]));
    seams.confirm_script = RefCell::new(VecDeque::from([Ok(Some(7))]));
    let standing: Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    );
    assert_eq!(standing, Standing::Usual);
    assert!(!*requested.borrow(), "a failed reading asks for no mount");
    assert!(!*waited.borrow());
    assert_eq!(entered.borrow().as_deref(), Some(slot.as_path()));
    remove(root.as_path());
}

/// A failed reading whose independent reading says absent is refused as unreadable,
/// never with the words that say the worktree is not mounted.
#[test]
fn a_failed_reading_with_no_confirmation_is_refused_as_unreadable() {
    let (common, slot, root, record) = a_case("failed-unreadable");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.mount_script = RefCell::new(VecDeque::from([Err(String::from(
        "the mount table omitted the clone's mount",
    ))]));
    seams.confirm_script = RefCell::new(VecDeque::from([Ok(None)]));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("a failed reading must not run the command");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(!line.contains("is not mounted"), "{line}");
    assert!(line.contains("could not be read"), "{line}");
    assert!(line.contains("no file is lost"), "{line}");
    assert!(line.contains("Type the same command again"), "{line}");
    assert!(
        !*requested.borrow(),
        "an unreadable mount asks for no mount"
    );
    assert!(!*waited.borrow());
    assert!(entered.borrow().is_none());
    remove(root.as_path());
}

/// One reading saying not mounted whose independent reading fails is not confirmed,
/// so the command is refused as unreadable and asks for no mount.
#[test]
fn a_not_mounted_reading_with_a_failed_confirmation_is_refused_as_unreadable() {
    let (common, slot, root, record) = a_case("absent-then-failed");
    let (mut seams, requested, waited, entered) = a_stand_in(None, None);
    seams.mount_script = RefCell::new(VecDeque::from([Ok(None)]));
    seams.confirm_script = RefCell::new(VecDeque::from([Err(String::from(
        "the independent reading failed",
    ))]));
    let Standing::Refused(line): Standing = standing_at_an_unmounted_clone(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        Some(slot.as_path()),
        &seams,
    ) else {
        panic!("an unconfirmed absent reading must not run the command");
    };
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(!line.contains("is not mounted"), "{line}");
    assert!(line.contains("could not be read"), "{line}");
    assert!(
        !*requested.borrow(),
        "an unconfirmed reading asks for no mount"
    );
    assert!(!*waited.borrow());
    assert!(entered.borrow().is_none());
    remove(root.as_path());
}
