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
    .map(|_done| return ());
}

#[test]
fn a_user_of_the_clone_that_leaves_after_the_unmount_lets_the_removal_go_through() {
    let holders: ScriptedHolders =
        ScriptedHolders::in_order(vec![a_scan_with_a_holder(), a_clear_scan()]);
    complete_over("wait-after-unmount", &holders, a_wait(), RemovalForce::none())
        .expect("the second scan is clear");
    assert!(holders.calls.get() > 1);
}

#[test]
fn a_holder_that_comes_back_before_a_delete_is_waited_for_again() {
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![
        a_clear_scan(),
        a_scan_with_a_holder(),
        a_clear_scan(),
    ]);
    complete_over("wait-before-delete", &holders, a_wait(), RemovalForce::none())
        .expect("the scan after the holder is clear");
}

#[test]
fn a_user_of_the_clone_that_stays_after_the_unmount_ends_the_removal_after_the_wait() {
    let holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    let started: Instant = Instant::now();
    let stop: RemovalStop = complete_over("wait-stays-after", &holders, a_wait(), RemovalForce::none())
        .expect_err("the holder never leaves");
    assert!(started.elapsed() >= SPAN);
    assert!(matches!(stop, RemovalStop::HoldersSeeTheClone { .. }), "{stop:?}");
}
