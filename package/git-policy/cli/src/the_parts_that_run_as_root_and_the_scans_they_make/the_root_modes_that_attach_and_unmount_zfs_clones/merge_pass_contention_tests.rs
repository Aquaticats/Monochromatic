//! What:
//!  Controls of the taker's contended paths:
//!  a held claim marks and runs nothing,
//!  a second claim attempt that wins runs the pass and drops the mark,
//!  and two takers started together run one pass between them and one extra.
//! Why:
//!  These are the races the design's tests 3 and 4 name,
//!  and each is forced by the device's own seams or by the test's own hold,
//!  never by a sleep or a delay
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "What a taker does",
//!  "What the marks guarantee,
//! and what they do not",
//!  and veto entry V4).
//!  A pass that ran beside another must fail here rather than pass:
//!  the counts are the answer and no window is timed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = runAMergePass(folder, pass); expect(held.refused).toBe(true); expect(theMark(folder)).toBe('present');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::merge_pass::{
    MOST_PASSES,
    run_a_merge_pass,
    run_a_merge_pass_seamed,
    run_for_event,
    run_for_event_seamed,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_mark::{
    MarkReading,
    the_mark_is_there,
    the_waiting_request_mark_is_there,
    write_the_mark,
    write_the_waiting_request_mark,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::run_claim::{
    ClaimAnswer,
    HeldRunClaim,
    take_the_run_claim,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweeps_folder::{
    RUN_CLAIM_PREFIX,
    SweepsFolder,
};
use crate::converting_the_main_checkout::single_owner_claim::{
    plant_claim_for_tests,
    unused_pid_for_tests,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::Duration;

/// One completed pass spends the test's budget.
const COST: Duration = Duration::from_millis(1);
/// A one-pass-per-hour window,
/// like the budget tests' fixture.
const LIMIT: super::super::pass_budget::PassLimit = super::super::pass_budget::PassLimit {
    allowance: COST,
    period: Duration::from_hours(1),
};

/// A new folder with one live window whose whole allowance is spent.
fn spent_folder(name: &str) -> SweepsFolder {
    let folder: SweepsFolder = folder(name);
    folder.prepare().expect("prepare a disposable folder");
    let window = super::super::pass_budget_record::charge(None, COST, COST, LIMIT.period);
    super::super::pass_budget_file::save_window(&folder, &window).expect("plant the spent window");
    return folder;
}

/// This test's folder,
/// which the thread's fixtures remove however the control ends.
fn folder(name: &str) -> SweepsFolder {
    let root: PathBuf = fixture(name);
    return SweepsFolder::at(root.join("sweeps"), rustix::process::geteuid().as_raw());
}

/// The report one pass answers with.
const REPORT: &str = "attached one clone";

/// A trigger whose claim is held by this test runs no pass and leaves the mark.
#[test]
fn a_held_claim_marks_and_runs_no_pass() {
    let folder: SweepsFolder = folder("merge-held");
    let ClaimAnswer::Held(hold) = take_the_run_claim(&folder) else {
        panic!("a free claim is taken");
    };
    let mut runs: usize = 0;
    let answer: String = run_a_merge_pass(&folder, || {
        runs += 1;
        return Ok(String::from(REPORT));
    })
    .expect_err("a held trigger did no work");
    assert_eq!(runs, 0, "a held trigger runs no pass");
    assert_eq!(the_mark_is_there(&folder), MarkReading::Present);
    assert!(
        answer.contains("another event-driven pass holds the run claim"),
        "the answer names the holder: {answer}"
    );
    assert!(
        answer.contains("another-pass-is-due stands"),
        "the answer says the mark covers the request: {answer}"
    );
    drop(hold);
}

/// A held claim whose second attempt wins runs the pass and drops the mark
/// that attempt wrote.
#[test]
fn a_held_claim_whose_second_attempt_wins_runs_the_pass() {
    let folder: SweepsFolder = folder("merge-second-attempt");
    let ClaimAnswer::Held(hold) = take_the_run_claim(&folder) else {
        panic!("a free claim is taken");
    };
    let mut held: Option<HeldRunClaim> = Some(hold);
    let mut let_go = || {
        let Some(claim) = held.take() else {
            return;
        };
        claim.release().expect("a claim this account may release");
    };
    let mut runs: usize = 0;
    let answer: String = run_a_merge_pass_seamed(
        &folder,
        || {
            runs += 1;
            return Ok(String::from(REPORT));
        },
        &mut let_go,
        &mut || {},
    )
    .expect("a pass the second attempt won");
    assert_eq!(runs, 1, "the second attempt is the one that runs the pass");
    assert!(answer.contains(REPORT), "the report is kept: {answer}");
    assert_eq!(
        the_mark_is_there(&folder),
        MarkReading::Absent,
        "the pass removed the mark its own attempt wrote"
    );
}

/// Two takers started together run one pass at a time:
/// the second finds the claim held and marks,
/// and the first answers that mark with one more pass.
#[test]
fn two_takers_started_together_run_one_pass_and_one_extra() {
    let folder: SweepsFolder = folder("merge-two-takers");
    let (entered, entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_finish, may_finish_rx): (Sender<()>, Receiver<()>) = channel();
    let mut second_runs: usize = 0;
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let mut handshakes: usize = 0;
            let mut first_runs: usize = 0;
            let answer: Result<String, String> = run_a_merge_pass(&worker_folder, || {
                handshakes += 1;
                // The other taker runs while this pass is inside the claim, so the interleaving is forced by the
                // control and never by a delay.
                if handshakes == 1 {
                    entered.send(()).expect("the control waits for this pass");
                    may_finish_rx
                        .recv()
                        .expect("the control lets this pass finish");
                }
                first_runs += 1;
                return Ok(String::from(REPORT));
            });
            return (answer, first_runs);
        });
        entered_rx.recv().expect("the first taker entered its pass");
        let held: Result<String, String> = run_a_merge_pass(&folder, || {
            second_runs += 1;
            return Ok(String::from(REPORT));
        });
        let mark_while_the_first_pass_runs: MarkReading = the_mark_is_there(&folder);
        // The first pass is let go before anything is asserted: a control that failed here would leave its own thread
        // inside that pass, and a thread this one waits on is a test the run's watchdog has to end.
        may_finish.send(()).expect("the first pass may finish");
        let (answer, first_runs): (Result<String, String>, usize) =
            worker.join().expect("the first taker's thread");
        let held_answer: String = held.expect_err("the second taker ran no pass");
        assert!(
            held_answer.contains("another event-driven pass holds the run claim"),
            "the second taker names the pass it found: {held_answer}"
        );
        assert_eq!(
            mark_while_the_first_pass_runs,
            MarkReading::Present,
            "the second taker left its request as the mark"
        );
        let pass_report: String = answer.expect("a pass that answered 0");
        assert!(
            pass_report.contains("one more pass"),
            "the first taker answered the mark with one more pass: {pass_report}"
        );
        assert_eq!(
            first_runs, MOST_PASSES,
            "one pass and one more, and no third"
        );
        assert_eq!(second_runs, 0, "the held taker ran no pass");
        assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
    });
}

/// The order from issue #7242:
/// a waiting trigger steps aside during the first pass while the budget is spent at its end,
/// and the holder's extra pass serves it anyway.
#[test]
fn a_trigger_that_steps_aside_during_the_first_pass_is_served_by_the_extra_pass_whatever_the_budget_says()
 {
    let folder: SweepsFolder = folder("waiting-journal");
    let (entered, entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_finish, may_finish_rx): (Sender<()>, Receiver<()>) = channel();
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let time = Cell::new(Duration::from_secs(10));
            let budget = super::super::pass_budget::PassBudget {
                limit: LIMIT,
                unanswered: &|| return Ok(false),
                now: &|| return Ok(time.get()),
            };
            let mut runs: usize = 0;
            let mut marks_gone: bool = false;
            let answer: Result<String, String> = run_for_event_seamed(
                &worker_folder,
                Some(&budget),
                || {
                    runs += 1;
                    if runs == 1 {
                        entered.send(()).expect("the control waits for this pass");
                        may_finish_rx
                            .recv()
                            .expect("the control lets this pass finish");
                        time.set(time.get() + COST);
                    } else {
                        marks_gone = !the_mark_is_there(&worker_folder).asks_for_a_pass()
                            && !the_waiting_request_mark_is_there(&worker_folder).asks_for_a_pass();
                    }
                    return Ok(String::from(REPORT));
                },
                &mut || {},
                &mut || {},
            );
            return (answer, runs, marks_gone);
        });
        entered_rx.recv().expect("the first pass entered");
        let b_budget = super::super::pass_budget::PassBudget {
            limit: LIMIT,
            unanswered: &|| return Ok(true),
            now: &|| return Ok(COST),
        };
        let mut b_runs: usize = 0;
        let b_answer = run_for_event_seamed(
            &folder,
            Some(&b_budget),
            || {
                b_runs += 1;
                return Ok(String::from(REPORT));
            },
            &mut || {},
            &mut || {},
        );
        may_finish.send(()).expect("the first pass may finish");
        let (answer, runs, marks_gone) = worker.join().expect("the first taker's thread");
        assert_eq!(b_runs, 0, "the trigger that stepped aside ran no pass");
        let refused = b_answer.expect_err("the trigger that stepped aside did no work");
        assert!(refused.contains("holds the run claim"), "{refused}");
        assert_eq!(
            runs, 2,
            "the first pass and one extra pass served the waiting request"
        );
        assert!(
            marks_gone,
            "the extra pass removed both marks before it listed clones"
        );
        let report: String = answer.expect("a pass that answered 0");
        assert!(
            report.contains("waiting request"),
            "the answer names the waiting-request pass: {report}"
        );
        assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
        assert_eq!(
            the_waiting_request_mark_is_there(&folder),
            MarkReading::Absent
        );
    });
}

/// A waiting trigger steps aside during the extra pass,
/// and a further pass for that new waiting request runs beyond the idle cap.
#[test]
fn a_trigger_that_steps_aside_during_the_extra_pass_is_served_by_a_further_pass() {
    let folder: SweepsFolder = spent_folder("waiting-during-extra");
    let (extra_entered, extra_entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_finish_extra, may_finish_extra_rx): (Sender<()>, Receiver<()>) = channel();
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let asked = Cell::new(0usize);
            let budget = super::super::pass_budget::PassBudget {
                limit: LIMIT,
                unanswered: &|| {
                    asked.set(asked.get() + 1);
                    return Ok(asked.get() <= 2);
                },
                now: &|| return Ok(COST),
            };
            let mut runs: usize = 0;
            let mut marks_gone: bool = false;
            let answer: Result<String, String> = run_for_event_seamed(
                &worker_folder,
                Some(&budget),
                || {
                    runs += 1;
                    if runs == 1 {
                        write_the_mark(&worker_folder)
                            .expect("an idle trigger asked for the extra pass");
                    } else if runs == 2 {
                        extra_entered.send(()).expect("the extra pass entered");
                        may_finish_extra_rx
                            .recv()
                            .expect("the control lets the extra pass finish");
                    } else {
                        marks_gone = !the_mark_is_there(&worker_folder).asks_for_a_pass()
                            && !the_waiting_request_mark_is_there(&worker_folder).asks_for_a_pass();
                    }
                    return Ok(String::from(REPORT));
                },
                &mut || {},
                &mut || {},
            );
            return (answer, runs, marks_gone);
        });
        extra_entered_rx.recv().expect("the extra pass entered");
        let b_budget = super::super::pass_budget::PassBudget {
            limit: LIMIT,
            unanswered: &|| return Ok(true),
            now: &|| return Ok(COST),
        };
        let mut b_runs: usize = 0;
        let b_answer = run_for_event_seamed(
            &folder,
            Some(&b_budget),
            || {
                b_runs += 1;
                return Ok(String::from(REPORT));
            },
            &mut || {},
            &mut || {},
        );
        may_finish_extra
            .send(())
            .expect("the extra pass may finish");
        let (answer, runs, marks_gone) = worker.join().expect("the first taker's thread");
        assert_eq!(b_runs, 0, "the trigger that stepped aside ran no pass");
        assert!(
            b_answer
                .expect_err("the trigger that stepped aside did no work")
                .contains("holds the run claim")
        );
        assert_eq!(
            runs,
            MOST_PASSES + 1,
            "a further pass served the new waiting request"
        );
        assert!(
            marks_gone,
            "the further pass removed both marks before it listed clones"
        );
        let report: String = answer.expect("a pass that answered 0");
        assert!(
            report.contains("waiting request"),
            "the answer names the waiting-request pass: {report}"
        );
        assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
        assert_eq!(
            the_waiting_request_mark_is_there(&folder),
            MarkReading::Absent
        );
    });
}

/// A waiting request that arrived between the first pass's release and the look is served by the extra pass.
#[test]
fn a_waiting_request_mark_written_between_release_and_look_is_served_despite_the_spent_budget() {
    let folder: SweepsFolder = folder("waiting-before-look");
    let time = Cell::new(Duration::from_secs(10));
    let budget = super::super::pass_budget::PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(false),
        now: &|| return Ok(time.get()),
    };
    let mut runs: usize = 0;
    let mut marks_gone: bool = false;
    let report: String = run_for_event_seamed(
        &folder,
        Some(&budget),
        || {
            runs += 1;
            if runs == 1 {
                time.set(time.get() + COST);
            } else {
                marks_gone = !the_mark_is_there(&folder).asks_for_a_pass()
                    && !the_waiting_request_mark_is_there(&folder).asks_for_a_pass();
            }
            return Ok(String::from(REPORT));
        },
        &mut || {},
        &mut || {
            write_the_waiting_request_mark(&folder)
                .expect("a trigger stepped aside with a waiting request");
            write_the_mark(&folder).expect("the trigger wrote the pass mark second");
        },
    )
    .expect("the waiting request passed the spent budget");
    assert_eq!(runs, 2, "the extra pass ran for the waiting request");
    assert!(
        marks_gone,
        "both marks were removed before the extra pass listed clones"
    );
    assert!(
        report.contains("waiting request"),
        "the answer names the waiting-request pass: {report}"
    );
    assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        MarkReading::Absent
    );
}

/// A waiting mark that stands after an invocation's last look is served by the next idle trigger,
/// even with a spent budget.
#[test]
fn a_waiting_request_mark_that_stands_after_the_last_look_is_served_by_an_idle_trigger() {
    let folder: SweepsFolder = spent_folder("waiting-after-look");
    let a_budget = super::super::pass_budget::PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(true),
        now: &|| return Ok(COST),
    };
    let mut a_runs: usize = 0;
    run_for_event(&folder, Some(&a_budget), || {
        a_runs += 1;
        return Ok(String::from(REPORT));
    })
    .expect("the first invocation answered");
    assert_eq!(a_runs, 1);
    let ClaimAnswer::Held(hold) = take_the_run_claim(&folder) else {
        panic!("a free claim is taken");
    };
    let b_budget = super::super::pass_budget::PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(true),
        now: &|| return Ok(COST),
    };
    let mut b_runs: usize = 0;
    let b_answer = run_for_event(&folder, Some(&b_budget), || {
        b_runs += 1;
        return Ok(String::from(REPORT));
    });
    assert_eq!(b_runs, 0, "the trigger whose claim was held ran no pass");
    assert!(
        b_answer
            .expect_err("the trigger stepped aside")
            .contains("holds the run claim")
    );
    hold.release()
        .expect("the holder lets the waiting trigger go");
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        MarkReading::Present
    );
    let c_budget = super::super::pass_budget::PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(false),
        now: &|| return Ok(COST),
    };
    let mut c_runs: usize = 0;
    let c_report: String = run_for_event(&folder, Some(&c_budget), || {
        c_runs += 1;
        return Ok(String::from(REPORT));
    })
    .expect("an idle trigger serves the waiting request");
    assert_eq!(
        c_runs, 1,
        "the idle trigger ran a pass for the waiting request"
    );
    assert!(c_report.contains(REPORT), "{c_report}");
    assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        MarkReading::Absent
    );
}

/// A holder that died leaves the waiting mark standing,
/// and the next idle trigger takes the free claim and serves it despite the spent budget.
#[test]
fn a_waiting_request_outlives_a_holder_that_died_and_is_served_by_an_idle_trigger() {
    let folder: SweepsFolder = spent_folder("waiting-holder-died");
    plant_claim_for_tests(
        folder.directory(),
        std::ffi::OsStr::new(RUN_CLAIM_PREFIX),
        1,
        unused_pid_for_tests(),
        "no process has this birth",
    );
    write_the_waiting_request_mark(&folder)
        .expect("a trigger stepped aside with a waiting request");
    write_the_mark(&folder).expect("the trigger wrote the pass mark second");
    let budget = super::super::pass_budget::PassBudget {
        limit: LIMIT,
        unanswered: &|| return Ok(false),
        now: &|| return Ok(COST),
    };
    let mut runs: usize = 0;
    let report: String = run_for_event(&folder, Some(&budget), || {
        runs += 1;
        return Ok(String::from(REPORT));
    })
    .expect("the dead holder's waiting mark lets an idle trigger pass");
    assert_eq!(
        runs, 1,
        "the idle trigger ran a pass for the waiting request"
    );
    assert!(report.contains(REPORT), "{report}");
    assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
    assert_eq!(
        the_waiting_request_mark_is_there(&folder),
        MarkReading::Absent
    );
}

/// A trigger that steps aside cannot read its own clone's request,
/// so it writes the waiting-request mark and the holder's extra pass is not held.
#[test]
fn a_trigger_that_cannot_read_its_waiting_request_steps_aside_and_its_extra_pass_runs() {
    let folder: SweepsFolder = folder("waiting-read-fails");
    let (entered, entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_finish, may_finish_rx): (Sender<()>, Receiver<()>) = channel();
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let time = Cell::new(Duration::from_secs(10));
            let budget = super::super::pass_budget::PassBudget {
                limit: LIMIT,
                unanswered: &|| return Ok(false),
                now: &|| return Ok(time.get()),
            };
            let mut runs: usize = 0;
            let answer: Result<String, String> = run_for_event_seamed(
                &worker_folder,
                Some(&budget),
                || {
                    runs += 1;
                    if runs == 1 {
                        entered.send(()).expect("the control waits for this pass");
                        may_finish_rx
                            .recv()
                            .expect("the control lets this pass finish");
                        time.set(time.get() + COST);
                    }
                    return Ok(String::from(REPORT));
                },
                &mut || {},
                &mut || {},
            );
            return (answer, runs);
        });
        entered_rx.recv().expect("the first pass entered");
        let b_budget = super::super::pass_budget::PassBudget {
            limit: LIMIT,
            unanswered: &|| return Err(String::from("the read of pool/clones/slot failed")),
            now: &|| return Ok(COST),
        };
        let mut b_runs: usize = 0;
        let b_answer = run_for_event_seamed(
            &folder,
            Some(&b_budget),
            || {
                b_runs += 1;
                return Ok(String::from(REPORT));
            },
            &mut || {},
            &mut || {},
        );
        may_finish.send(()).expect("the first pass may finish");
        let (answer, runs) = worker.join().expect("the first taker's thread");
        assert_eq!(b_runs, 0, "the trigger that stepped aside ran no pass");
        let refused = b_answer.expect_err("the trigger that stepped aside did no work");
        assert!(refused.contains("could not be checked"), "{refused}");
        assert!(
            refused.contains("the read of pool/clones/slot failed"),
            "{refused}"
        );
        assert!(refused.contains("holds the run claim"), "{refused}");
        assert_eq!(
            runs, 2,
            "the waiting request was treated as waiting and its pass ran"
        );
        let report: String = answer.expect("a pass that answered 0");
        assert!(report.contains("waiting request"), "{report}");
        assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
        assert_eq!(
            the_waiting_request_mark_is_there(&folder),
            MarkReading::Absent
        );
    });
}

/// A waiting trigger that steps aside while the holder's first pass is itself held by the spent budget
/// is served by a pass after the claim is released.
#[test]
fn a_waiting_trigger_that_steps_aside_during_a_held_first_pass_is_served_after_the_release() {
    let folder: SweepsFolder = spent_folder("waiting-during-held-first");
    let (entered, entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_continue, may_continue_rx): (Sender<()>, Receiver<()>) = channel();
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let calls = Cell::new(0usize);
            let budget = super::super::pass_budget::PassBudget {
                limit: LIMIT,
                unanswered: &|| return Ok(false),
                now: &|| {
                    calls.set(calls.get() + 1);
                    if calls.get() == 1 {
                        entered
                            .send(())
                            .expect("the control waits inside the budget read");
                        may_continue_rx
                            .recv()
                            .expect("the control lets the budget read finish");
                    }
                    return Ok(COST);
                },
            };
            let mut runs: usize = 0;
            let answer: Result<String, String> =
                run_for_event(&worker_folder, Some(&budget), || {
                    runs += 1;
                    return Ok(String::from(REPORT));
                });
            return (answer, runs);
        });
        entered_rx
            .recv()
            .expect("the holder is inside the budget read");
        let b_budget = super::super::pass_budget::PassBudget {
            limit: LIMIT,
            unanswered: &|| return Ok(true),
            now: &|| return Ok(COST),
        };
        let mut b_runs: usize = 0;
        let b_answer = run_for_event(&folder, Some(&b_budget), || {
            b_runs += 1;
            return Ok(String::from(REPORT));
        });
        assert_eq!(b_runs, 0, "the trigger that stepped aside ran no pass");
        assert!(
            b_answer
                .expect_err("the trigger that stepped aside did no work")
                .contains("holds the run claim")
        );
        may_continue.send(()).expect("the budget read may finish");
        let (answer, runs) = worker.join().expect("the holder's thread");
        assert_eq!(
            runs, 1,
            "the waiting trigger's pass ran after the held pass released the claim"
        );
        let report: String = answer.expect("the waiting pass answered 0");
        assert!(report.contains("waiting request"), "{report}");
        assert_eq!(the_mark_is_there(&folder), MarkReading::Absent);
        assert_eq!(
            the_waiting_request_mark_is_there(&folder),
            MarkReading::Absent
        );
    });
}

/// The control:
/// a trigger that steps aside with no waiting request only marks idle work,
/// so a spent budget still holds the extra pass.
#[test]
fn an_idle_trigger_that_steps_aside_still_has_its_extra_pass_held_by_a_spent_budget() {
    let folder: SweepsFolder = folder("waiting-idle-control");
    let (entered, entered_rx): (Sender<()>, Receiver<()>) = channel();
    let (may_finish, may_finish_rx): (Sender<()>, Receiver<()>) = channel();
    let worker_folder: SweepsFolder = folder.clone();
    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let time = Cell::new(Duration::from_secs(10));
            let budget = super::super::pass_budget::PassBudget {
                limit: LIMIT,
                unanswered: &|| return Ok(false),
                now: &|| return Ok(time.get()),
            };
            let mut runs: usize = 0;
            let answer: Result<String, String> = run_for_event_seamed(
                &worker_folder,
                Some(&budget),
                || {
                    runs += 1;
                    if runs == 1 {
                        entered.send(()).expect("the control waits for this pass");
                        may_finish_rx
                            .recv()
                            .expect("the control lets this pass finish");
                        time.set(time.get() + COST);
                    }
                    return Ok(String::from(REPORT));
                },
                &mut || {},
                &mut || {},
            );
            return (answer, runs);
        });
        entered_rx.recv().expect("the first pass entered");
        let b_budget = super::super::pass_budget::PassBudget {
            limit: LIMIT,
            unanswered: &|| return Ok(false),
            now: &|| return Ok(COST),
        };
        let mut b_runs: usize = 0;
        let b_answer = run_for_event_seamed(
            &folder,
            Some(&b_budget),
            || {
                b_runs += 1;
                return Ok(String::from(REPORT));
            },
            &mut || {},
            &mut || {},
        );
        may_finish.send(()).expect("the first pass may finish");
        let (answer, runs) = worker.join().expect("the first taker's thread");
        assert_eq!(b_runs, 0, "the idle trigger ran no pass");
        assert!(
            b_answer
                .expect_err("the idle trigger stepped aside")
                .contains("holds the run claim")
        );
        assert_eq!(
            runs, 1,
            "the extra pass for idle work is still held by the spent budget"
        );
        let report: String = answer.expect("the first pass answered");
        assert!(
            report.contains("held: the pass budget is spent"),
            "{report}"
        );
        assert_eq!(the_mark_is_there(&folder), MarkReading::Present);
        assert_eq!(
            the_waiting_request_mark_is_there(&folder),
            MarkReading::Absent
        );
    });
}
