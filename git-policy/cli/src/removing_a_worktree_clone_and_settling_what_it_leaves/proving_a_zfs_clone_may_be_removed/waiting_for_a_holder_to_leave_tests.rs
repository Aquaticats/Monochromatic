//! What:
//!  The controls of the wait a blocked removal makes before it cancels.
//! Why:
//!  A holder that leaves must let the removal through,
//!  one that stays must end it after a bounded while with a message that names it,
//!  and normal runs never show the wait,
//!  so these make it wait and time it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(enter(blockedTwice)).toSucceed();
//! expect(elapsed(() => enter(blockedForever))).toBeGreaterThanOrEqual(span);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    AStagingFolderAControlAnswers,
    ClearingDevice,
    EpochProbe,
    LivePool,
    NOW,
    ORIGIN_OWN_NAME,
    ScriptedClock,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    a_scan_with_a_holder,
    complete_with,
    the_budget,
    the_checks_pool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    EnteredRemoval,
    RemovalEntry,
    enter_the_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::RELEASE_WAIT;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::hold_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::{
    TheCancellationFailed,
    TheCancelledRemoval,
    TheRemovalCancelling,
    TheStoppedRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    AKeeper,
    AWayOfKeeping,
    WhoKeepsItBusy,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    Error,
    Operation,
};
use std::path::PathBuf;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::{
    Cell,
    RefCell,
};
use std::rc::Rc;
use std::time::{
    Duration,
    Instant,
};

/// The slot every fixture removal names.
const SLOT: &str = "fix-flaky-test";

/// How long the fixture waits.
const SPAN: Duration = Duration::from_millis(600);

/// How long the fixture pauses between two tries.
const PAUSE: Duration = Duration::from_millis(50);

/// The words the blocking answers carry,
/// which the final stop has to keep.
const HELD_BY: &str = "process 4242 (editor) holds the clone";

/// An unmount that answers the handler's busy rollback for its first `blocked` requests.
struct ABusyUnmount {
    /// How many requests are answered busy.
    blocked: usize,
    /// The step the busy answers name.
    step: &'static str,
    /// How many requests arrived.
    asked: Cell<usize>,
    /// Every nonce a request carried.
    nonces: RefCell<Vec<String>>,
    /// The wait the removal is given.
    wait: Option<TheWaitForAHolderToLeave>,
}

impl ABusyUnmount {
    fn new(
        blocked: usize,
        step: &'static str,
        wait: Option<TheWaitForAHolderToLeave>,
    ) -> ABusyUnmount {
        return ABusyUnmount {
            blocked,
            step,
            asked: Cell::new(0),
            nonces: RefCell::new(Vec::new()),
            wait,
        };
    }
}

impl RemovalUnmount for ABusyUnmount {
    fn the_wait_for_a_holder(&self) -> Option<&TheWaitForAHolderToLeave> {
        return self.wait.as_ref();
    }

    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _values: &NvList,
        the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        let before: usize = self.asked.get();
        self.asked.set(before + 1);
        self.nonces
            .borrow_mut()
            .push(String::from(intent.nonce.as_str()));
        if before < self.blocked {
            return Err(RemovalStop::UnmountFailed {
                step: String::from(self.step),
                said: String::from(HELD_BY),
            });
        }
        return Ok(UnmountAnswer {
            dataset: the_pools_answer,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

fn a_wait() -> Option<TheWaitForAHolderToLeave> {
    return Some(TheWaitForAHolderToLeave::over(SPAN, PAUSE));
}

fn enter(
    fixture: &RemovalFixture,
    unmount: &ABusyUnmount,
) -> Result<EnteredRemoval, RemovalStop> {
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    return enter_the_removal(
        &entry,
        &fixture.healthy_pool(),
        unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    );
}

#[test]
fn a_holder_that_leaves_during_the_wait_lets_the_removal_go_through() {
    let steps: [&'static str; 3] = ["bind-gone", "bind-present", RefusalWord::HolderHeld.word()];
    for step in steps {
        let fixture: RemovalFixture = RemovalFixture::healthy("wait-leaves");
        let unmount: ABusyUnmount = ABusyUnmount::new(2, step, a_wait());
        let started: Instant = Instant::now();
        enter(&fixture, &unmount).expect("the third request goes through");
        assert_eq!(unmount.asked.get(), 3, "{step}");
        assert!(started.elapsed() >= PAUSE * 2, "{step}: two pauses");
        let nonces = unmount.nonces.borrow();
        assert_ne!(nonces[0], nonces[1], "each request is its own");
        assert_ne!(nonces[1], nonces[2], "each request is its own");
    }
}

#[test]
fn a_holder_that_stays_is_waited_for_and_then_named() {
    let fixture: RemovalFixture = RemovalFixture::healthy("wait-stays");
    let unmount: ABusyUnmount = ABusyUnmount::new(usize::MAX, "bind-gone", a_wait());
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let started: Instant = Instant::now();
    let stop: RemovalStop = enter(&fixture, &unmount).expect_err("the holder never leaves");
    let waited: Duration = started.elapsed();
    assert!(waited >= SPAN, "waited {waited:?}");
    assert!(unmount.asked.get() > 1, "asked {}", unmount.asked.get());
    assert!(stop.message().contains(HELD_BY), "{}", stop.message());
    let lines: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let said: Vec<&String> = lines
        .iter()
        .filter(|line| return line.contains("trying again"))
        .collect();
    assert_eq!(said.len(), 1, "said once: {lines:?}");
    assert!(said[0].contains(SLOT), "{}", said[0]);
    assert!(said[0].contains(HELD_BY), "{}", said[0]);
}

/// An add waits as long and pauses as long as a typed removal,
/// and its line says that an add waits and that it finishes the worktree after.
#[test]
fn an_add_that_waits_pauses_and_says_it_finishes_from_the_copy() {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let wait: TheWaitForAHolderToLeave = TheWaitForAHolderToLeave::for_an_add();
    let pause: Duration = RELEASE_WAIT.expect("the pause between two tries is set");
    let started: Instant = Instant::now();
    assert!(wait.another_try(SLOT, HELD_BY), "the while has just begun");
    assert!(
        started.elapsed() >= pause,
        "one pause: {:?}",
        started.elapsed()
    );
    let lines: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    assert_eq!(lines.len(), 1, "{lines:?}");
    for words in [
        SLOT,
        HELD_BY,
        "cannot yet throw away a copy it made",
        "before it finishes the worktree from that copy",
    ] {
        assert!(lines[0].contains(words), "{words}: {}", lines[0]);
    }
    let longest: String = format!(
        "up to {} s",
        LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT.as_secs()
    );
    assert!(lines[0].contains(longest.as_str()), "{}", lines[0]);
    assert!(!lines[0].contains("cancels"), "{}", lines[0]);
}

#[test]
fn a_removal_that_does_not_wait_asks_once() {
    let fixture: RemovalFixture = RemovalFixture::healthy("wait-none");
    let unmount: ABusyUnmount = ABusyUnmount::new(1, "bind-gone", None);
    enter(&fixture, &unmount).expect_err("the commit service comes back later instead");
    assert_eq!(unmount.asked.get(), 1);
}

#[test]
fn a_step_that_is_no_holder_is_not_asked_again() {
    let fixture: RemovalFixture = RemovalFixture::healthy("wait-other-step");
    let unmount: ABusyUnmount = ABusyUnmount::new(1, "receipt", a_wait());
    enter(&fixture, &unmount).expect_err("a missing answer is no holder");
    assert_eq!(unmount.asked.get(), 1);
}

#[test]
fn two_forces_do_not_wait_and_fewer_do() {
    let unmount: ABusyUnmount = ABusyUnmount::new(0, "bind-gone", a_wait());
    assert!(unmount.the_wait_under(RemovalForce::none()).is_some());
    assert!(unmount.the_wait_under(RemovalForce::of_count(1)).is_some());
    assert!(unmount.the_wait_under(RemovalForce::of_count(2)).is_none());
}

/// One completion whose scans answer `holders`,
/// over an unmount that succeeds and waits as stated.
fn complete_over(
    name: &str,
    holders: &ScriptedHolders,
    wait: Option<TheWaitForAHolderToLeave>,
    force: RemovalForce,
) -> Result<(), RemovalStop> {
    let fixture: RemovalFixture = a_fixture(name);
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let unmount: ABusyUnmount = ABusyUnmount::new(0, "bind-gone", wait);
    return complete_with(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        NOW,
        &AStagingFolderAControlAnswers::making_nothing(),
        &unmount,
        force,
    )
    .map(drop);
}

#[test]
fn a_user_of_the_clone_that_leaves_after_the_unmount_lets_the_removal_go_through() {
    let holders: ScriptedHolders =
        ScriptedHolders::in_order(vec![a_scan_with_a_holder(), a_clear_scan()]);
    complete_over(
        "wait-after-unmount",
        &holders,
        a_wait(),
        RemovalForce::none(),
    )
    .expect("the second scan is clear");
    assert!(holders.calls.get() > 1);
}

#[test]
fn a_holder_that_comes_back_before_a_delete_is_waited_for_again() {
    let holders: ScriptedHolders =
        ScriptedHolders::in_order(vec![a_clear_scan(), a_scan_with_a_holder(), a_clear_scan()]);
    complete_over(
        "wait-before-delete",
        &holders,
        a_wait(),
        RemovalForce::none(),
    )
    .expect("the scan after the holder is clear");
}

#[test]
fn a_user_of_the_clone_that_stays_after_the_unmount_ends_the_removal_after_the_wait() {
    let holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    let started: Instant = Instant::now();
    let stop: RemovalStop =
        complete_over("wait-stays-after", &holders, a_wait(), RemovalForce::none())
            .expect_err("the holder never leaves");
    assert!(started.elapsed() >= SPAN);
    assert!(
        matches!(stop, RemovalStop::HoldersSeeTheClone { .. }),
        "{stop:?}"
    );
}

/// A head destroy the pool refuses as busy for a while after the first request,
/// then takes.
struct AHeadBusyForAWhile<'a> {
    inner: ScriptedHead,
    busy_for: Duration,
    first: &'a Cell<Option<Instant>>,
}

impl DatasetDestroyDevice for AHeadBusyForAWhile<'_> {
    fn destroy_the_dataset(
        &self,
        name: &str,
    ) -> Result<Option<NvList>, DeviceError> {
        let first: Instant = self.first.get().unwrap_or_else(Instant::now);
        self.first.set(Some(first));
        if first.elapsed() < self.busy_for {
            return Err(DeviceError::Request {
                source: Error::Call {
                    operation: Operation::Destroy,
                    target: String::from(name),
                    errno: libc::EBUSY,
                },
            });
        }
        return self.inner.destroy_the_dataset(name);
    }
}

/// An answer that puts the clone back by saying the holders it was handed.
struct SaysTheHolders;

impl TheRemovalCancelling for SaysTheHolders {
    fn cancel_the_removal(
        &self,
        request: &TheStoppedRemoval<'_>,
    ) -> Result<TheCancelledRemoval, TheCancellationFailed> {
        return Ok(TheCancelledRemoval {
            lines: request.holders.to_vec(),
            code: 1,
        });
    }
}

/// What one refused destroy came to.
struct ARefusedDestroy {
    ended: Result<(), RemovalStop>,
    fixture: RemovalFixture,
    searched: usize,
}

/// One completion over a head that stays busy for `busy_for`,
/// with a search that finds one overlay.
fn a_refused_destroy(
    name: &str,
    busy_for: Duration,
    wait: Option<TheWaitForAHolderToLeave>,
    cancelling: Option<&dyn TheRemovalCancelling>,
) -> ARefusedDestroy {
    let fixture: RemovalFixture = a_fixture(name);
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let first: Cell<Option<Instant>> = Cell::new(None);
    let head: AHeadBusyForAWhile<'_> = AHeadBusyForAWhile {
        inner: ScriptedHead::succeeding(
            fixture.plan_folder(),
            fixture.recorded().clone_guid,
            Rc::clone(&hidden),
        ),
        busy_for,
        first: &first,
    };
    let mut holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    holders.keeping = WhoKeepsItBusy {
        keepers: vec![AKeeper {
            pid: std::process::id(),
            words: String::from("process 4242 (keeper)"),
            ways: vec![AWayOfKeeping::ALayer {
                option: String::from("lowerdir"),
                folder: PathBuf::from("/w/build"),
                at: PathBuf::from("/var/tmp/merge"),
            }],
            namespace: Some(String::from("mnt:[4026532001]")),
            in_our_mount_namespace: false,
            in_another_user_namespace: true,
            others_in_the_namespace: 0,
        }],
        ..WhoKeepsItBusy::default()
    };
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let unmount: ABusyUnmount = ABusyUnmount::new(0, "bind-gone", wait);
    let ended: Result<(), RemovalStop> = complete_with(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling,
            budget: the_budget(),
        },
        NOW,
        &AStagingFolderAControlAnswers::making_nothing(),
        &unmount,
        RemovalForce::none(),
    )
    .map(drop);
    let searched: usize = holders.searched.get();
    return ARefusedDestroy {
        ended,
        fixture,
        searched,
    };
}

/// Longer than the destroy's own re-ask of one second,
/// and ends within the fixture's wait after it.
const BUSY_FOR_A_WHILE: Duration = Duration::from_millis(1300);

/// Longer than any wait of a control.
const BUSY_FOR_GOOD: Duration = Duration::from_secs(3600);

#[test]
fn a_destroy_refused_as_busy_is_asked_again_and_goes_through_when_the_holder_leaves() {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let came: ARefusedDestroy =
        a_refused_destroy("refused-passes", BUSY_FOR_A_WHILE, a_wait(), None);
    came.ended.expect("the destroy goes through on a later try");
    assert_eq!(came.searched, 0, "nobody is named for a block that passed");
    let lines: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let said: Vec<&String> = lines
        .iter()
        .filter(|line| return line.contains("trying again"))
        .collect();
    assert_eq!(said.len(), 1, "said once: {lines:?}");
    assert!(said[0].contains("refused to destroy"), "{}", said[0]);
}

#[test]
fn a_destroy_that_stays_refused_hands_the_cancelled_report_who_keeps_it_and_records_them() {
    let came: ARefusedDestroy = a_refused_destroy(
        "refused-stays",
        BUSY_FOR_GOOD,
        a_wait(),
        Some(&SaysTheHolders),
    );
    let stop: RemovalStop = came.ended.expect_err("the pool never takes it");
    assert_eq!(came.searched, 1, "searched once, after the wait");
    for said in [
        "process 4242 (keeper)",
        "as a layer (lowerdir)",
        "nsenter --target",
    ] {
        assert!(stop.message().contains(said), "{said}: {}", stop.message());
    }
    let held = hold_of(came.fixture.common(), SLOT).expect("the holders are recorded");
    assert_eq!(held.holders.len(), 1, "{held:?}");
}

#[test]
fn a_destroy_refused_with_nobody_to_put_the_clone_back_names_who_keeps_it_too() {
    let came: ARefusedDestroy = a_refused_destroy("refused-alone", BUSY_FOR_GOOD, None, None);
    let stop: RemovalStop = came.ended.expect_err("the pool never takes it");
    assert!(
        matches!(stop, RemovalStop::TheDestroyStillMetAHolder { .. }),
        "{stop:?}"
    );
    assert!(
        stop.message().contains("process 4242 (keeper)"),
        "{}",
        stop.message()
    );
}
