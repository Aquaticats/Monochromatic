//! What:
//!  Real claims,
//!  marks and accounts under a clock advanced by each test's pass.
//! Why:
//!  A held invocation must do no work.
//!  An event about an unanswered request must still get its receipt and pay its cost.
//!  Both decisions repeat under the second claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runForEvent(folder, spent, () => fail('must be held'));
//! ```

use super::super::merge_pass::run_for_event;
use super::super::pass_budget_file::NAME;
use super::super::pass_mark::{
    the_mark_is_there,
    the_waiting_request_mark_is_there,
    write_the_mark,
    write_the_waiting_request_mark,
};
use super::{
    ACTIVE_LIMIT,
    Duration,
    PassBudget,
    PassLimit,
    SweepsFolder,
    Window,
    boot_time,
    charge,
    read_window,
    save_window,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::attaching_sweep_mode::the_active_budget_for_event;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::EventIdentity;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::cell::Cell;
use std::fs;

/// One pass spends the test's budget.
const COST: Duration = Duration::from_millis(1);
/// The one-pass-per-hour control in M3 of the lost event design.
const LIMIT: PassLimit = PassLimit {
    allowance: COST,
    period: Duration::from_hours(1),
};
/// One completed pass's report.
const REPORT: &str = "examined this clone";

/// Plant one live window with exactly its allowance spent.
fn spent(name: &str) -> SweepsFolder {
    let folder = SweepsFolder::at(
        fixture(name).join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    folder.prepare().expect("prepare a disposable folder");
    let window = charge(None, COST, COST, LIMIT.period);
    save_window(&folder, &window).expect("plant the first charge");
    return folder;
}

/// Hold a static boot time for invocations that never enumerate.
fn idle_budget() -> PassBudget<'static> {
    return PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(false),
        now: &|| return Ok(COST),
    };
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
    let folder: SweepsFolder = SweepsFolder::at(
        fixture("manual-sweep-unbudgeted").join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    folder.prepare().expect("prepare the sweeps folder");
    let opened: Duration = boot_time().expect("read the boot clock");
    let window = charge(None, opened, COST, LIMIT.period);
    save_window(&folder, &window).expect("plant the spent window");
    let event: EventIdentity = EventIdentity::of(None, None);
    let budget = the_active_budget_for_event(&event, &boot_time);
    assert!(
        budget.is_none(),
        "a manual sweep carries no event the idle budget could judge"
    );
    let named: EventIdentity = EventIdentity::of(Some("pool"), None);
    assert!(
        the_active_budget_for_event(&named, &boot_time).is_some(),
        "an event that names a pool still runs under the idle budget"
    );
    let answered: Result<String, String> = run_for_event(&folder, budget.as_ref(), || {
        return Ok(String::from(REPORT));
    });
    let report: String = answered.expect("a manual sweep is not held by the idle budget");
    assert!(report.contains(REPORT), "the pass ran: {report}");
}

/// Exercise the configured limit on the same clock as the stored first charge.
/// The project chose one second per minute on 2026-12-13.
#[test]
fn the_shipping_limit_holds_general_events_until_the_first_charge_is_a_minute_old() {
    let folder = spent("active-sweep-allowance");
    let time = Cell::new(COST);
    let budget = PassBudget {
        limit: ACTIVE_LIMIT.expect("general events must share the sweep allowance"),
        now: &|| return Ok(time.get()),
        ..idle_budget()
    };
    let allowance = Duration::from_secs(1);
    let period = Duration::from_mins(1);
    let finish = || {
        time.set(time.get() + allowance - COST);
        return Ok(String::from(REPORT));
    };
    let first = run_for_event(&folder, Some(&budget), finish).expect("use the remaining time");
    assert!(first.contains(REPORT));
    time.set(period);
    let held = run_for_event(&folder, Some(&budget), finish).expect_err("the window is still open");
    assert!(held.contains("held: the pass budget is spent"), "{held}");
    time.set(COST + period);
    let next = run_for_event(&folder, Some(&budget), finish).expect("the window has ended");
    assert!(next.contains(REPORT));
}

#[test]
fn an_idle_event_is_held_once_before_the_mark_or_a_receipt_can_be_removed() {
    let folder = spent("spent-pass-cost");
    let receipt = folder.directory().join("receipt");
    let report = run_for_event(&folder, Some(&idle_budget()), || {
        fs::write(&receipt, REPORT).expect("stand in for the receipt writer");
        return Ok(String::from(REPORT));
    })
    .expect_err("a spent idle event must be held");
    assert_eq!(report.matches("held: the pass budget is spent").count(), 1);
    assert!(report.contains(&format!("{} ms spent", COST.as_millis())));
    assert!(report.contains(&format!("{} s from", LIMIT.period.as_secs())));
    assert!(the_mark_is_there(&folder).asks_for_a_pass());
    assert!(!receipt.exists());
}

#[test]
fn a_waiting_request_mark_passes_a_spent_budget_and_goes_before_the_pass() {
    let folder = spent("waiting-request-mark-budget");
    write_the_waiting_request_mark(&folder)
        .expect("a trigger stepped aside with a waiting request");
    let mut runs: usize = 0;
    let mut marks_were_gone: bool = false;
    let report = run_for_event(&folder, Some(&idle_budget()), || {
        runs += 1;
        marks_were_gone = !the_waiting_request_mark_is_there(&folder).asks_for_a_pass()
            && !the_mark_is_there(&folder).asks_for_a_pass();
        return Ok(String::from(REPORT));
    })
    .expect("the waiting request passed the spent budget");
    assert_eq!(runs, 1, "one pass ran for the waiting request");
    assert!(marks_were_gone, "both marks were gone before the pass ran");
    assert!(report.contains(REPORT), "the report is kept: {report}");
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        super::super::pass_mark::MarkReading::Absent
    );
    assert_eq!(
        the_mark_is_there(&folder),
        super::super::pass_mark::MarkReading::Absent
    );
}

#[test]
fn a_waiting_request_mark_that_cannot_be_removed_is_reported_and_not_looped_on() {
    let folder = spent("waiting-request-mark-removal-fails");
    fs::create_dir(folder.waiting_request_mark_path())
        .expect("a folder where the waiting mark goes");
    let mut runs: usize = 0;
    let report = run_for_event(&folder, Some(&idle_budget()), || {
        runs += 1;
        return Ok(String::from(REPORT));
    })
    .expect("the waiting request passed the spent budget once");
    assert_eq!(
        runs, 1,
        "a waiting mark that could not be removed is not looped on"
    );
    assert!(report.contains("could not be removed"), "{report}");
    assert!(report.contains(REPORT), "{report}");
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        super::super::pass_mark::MarkReading::Present
    );
}

#[test]
fn a_missing_answer_passes_a_spent_budget_and_an_answered_second_attempt_is_held() {
    let folder = spent("unanswered-pass-cost");
    let now = Cell::new(COST);
    let receipt = folder.directory().join("receipt");
    let asked = Cell::new(0);
    let budget = PassBudget {
        limit: LIMIT,
        unanswered: &|| {
            asked.set(asked.get() + 1);
            return Ok(!receipt.exists());
        },
        now: &|| return Ok(now.get()),
    };
    let report = run_for_event(&folder, Some(&budget), || {
        assert!(!receipt.exists(), "the answered extra pass was not held");
        fs::write(&receipt, REPORT).expect("publish the answer");
        now.set(now.get() + COST);
        write_the_mark(&folder).expect("another event asks for an extra pass");
        return Ok(String::from(REPORT));
    })
    .expect("the first pass ran");
    assert_eq!(asked.get(), super::super::merge_pass::MOST_PASSES);
    assert!(report.contains("held: the pass budget is spent"));
    assert!(report.contains(REPORT));
    assert_eq!(
        fs::read_to_string(&receipt).expect("read the answer"),
        REPORT
    );
    let window: Window = read_window(&folder, now.get())
        .expect("read the charges")
        .expect("a window");
    assert_eq!(window.spent, COST + COST);
    assert!(the_mark_is_there(&folder).asks_for_a_pass());
}

#[test]
fn a_refused_pass_under_the_limit_counts_and_the_exact_boundary_resets_it() {
    let folder = spent("under-budget");
    let time = Cell::new(COST);
    let rule = PassBudget {
        limit: PassLimit {
            allowance: COST + COST,
            ..LIMIT
        },
        now: &|| return Ok(time.get()),
        unanswered: &|| return Ok(false),
    };
    let did_work = || {
        time.set(time.get() + COST);
        return Err(String::from(REPORT));
    };
    let answer = run_for_event(&folder, Some(&rule), did_work).expect_err("the pass refused");
    assert!(answer.contains(REPORT));
    assert_eq!(
        read_window(&folder, time.get())
            .expect("read")
            .expect("window")
            .spent,
        rule.limit.allowance
    );
    time.set(COST + LIMIT.period);
    let fresh = run_for_event(&folder, Some(&rule), did_work).expect_err("the pass refused again");
    assert!(fresh.contains(REPORT));
    let window = read_window(&folder, time.get())
        .expect("read")
        .expect("new window");
    assert_eq!(window.spent, COST);
    assert_eq!(window.opened, time.get());
}

#[test]
fn a_broken_budget_or_a_directory_in_place_of_the_mark_does_not_hold_the_pass() {
    let folder = spent("broken-pass-cost");
    let budget = idle_budget();
    fs::create_dir(folder.pass_mark_path()).expect("a mark which cannot be removed");
    let report = run_for_event(&folder, Some(&budget), || return Ok(String::from(REPORT)))
        .expect("mark trouble permits work");
    assert!(report.contains("not a regular file"), "{report}");
    assert!(report.contains(REPORT));
    fs::remove_dir(folder.pass_mark_path()).expect("remove the control directory");
    fs::write(folder.directory().join(NAME), "incomplete").expect("damage the budget");
    let next = run_for_event(&folder, Some(&budget), || return Ok(String::from(REPORT)))
        .expect("a broken budget permits work");
    assert!(next.contains("the pass budget was not applied"), "{next}");
    assert!(next.contains(NAME));
    assert!(next.contains(REPORT));
}

#[test]
fn a_lost_answer_is_served_before_a_broken_budget_can_be_read() {
    let folder = spent("late-budget-read");
    fs::write(folder.directory().join(NAME), "incomplete").expect("damage the budget");
    let budget = PassBudget {
        unanswered: &|| return Ok(true),
        ..idle_budget()
    };
    let report = run_for_event(&folder, Some(&budget), || return Ok(String::from(REPORT)))
        .expect("unanswered work passes");
    assert!(report.contains(REPORT));
    assert!(
        report.contains("elapsed time could not be charged"),
        "{report}"
    );
    assert!(!report.contains("the pass budget was not applied"));
}
