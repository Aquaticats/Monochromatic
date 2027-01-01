//! Controls of one companion run:
//!  the pass on this host,
//!  the skip as a host answers it,
//!  the arm failure a defect answers,
//!  the waiting for a late child and the finding of an ended one,
//!  the two runs that end before any record,
//!  the control arm that runs nothing,
//!  and the sentence a missing runtime folder prints.
//!
//! Each control runs the real parent over the real child in a run directory it makes under a fixture root of its own,
//! and the pass control names the host it could not run on rather than passing in silence.
//! No control reads or changes the environment of this process:
//! the runtime folder is the input the add route resolves,
//! so a control passes one of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runUnder(runtimeFolder('skip'), { kind: 'fixture', fixture: { step: 'uid-map', errno: 1 } }).kind).toBe('skipped');
//! ```

use super::{
    run_under,
    run_under_waiting,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_buffers::Fixture;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_calls::{
    CompanionCall,
    Failure,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_lines::{
    CompanionVerdict,
    Refusal,
    THE_FALLBACK_ROUTE,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_process_calls::Exit;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_records::{
    Decoded,
    StepRecord,
    decode_all,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_scratch::{
    RuntimeFolder,
    ScratchRefusal,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_settings::{
    Settings,
    user_namespace_entry_exists,
};
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_steps::CompanionStep;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_test_switch::Switch;
/// When a wait that goes on says so.
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_wait_until_the_child_ends::{
    HearsThatTheWaitGoesOn,
    Waiting,
};
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

/// The acknowledgement a host without user namespaces names,
/// which the wrapper's own namespace control already reads.
const NO_USER_NAMESPACE_ACKNOWLEDGED: &str = "CLI_GIT_NO_USER_NAMESPACE_ACKNOWLEDGED";

/// What:
///  The runtime folder one control keeps its run under,
///  inside a fixture root the control owns.
/// Why:
///  The companion takes its runtime folder as an input,
///  so a control names a folder of its own and never the process's `XDG_RUNTIME_DIR`:
///  the gate's container sets none,
///  and a control that read the variable would pass only on a host whose session made one.
fn runtime_folder(name: &str) -> RuntimeFolder {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_with_prefix("account-companion", name);
    return RuntimeFolder::at(root.as_path()).expect("the fixture root is a directory");
}

/// What:
///  Every step passes on a host that gives this account a user namespace,
///  which is what makes the other controls' failures mean something.
#[test]
fn every_step_passes_on_a_host_that_gives_a_user_namespace() {
    let verdict: CompanionVerdict = run_under(&runtime_folder("every-step-passes"), Switch::None);
    match &verdict {
        CompanionVerdict::Passed => assert!(verdict.lines().is_empty(), "a pass prints nothing"),
        CompanionVerdict::Skipped {
            skip,
        } => {
            assert!(
                std::env::var_os(NO_USER_NAMESPACE_ACKNOWLEDGED).is_some(),
                "this host refused the companion its user namespace ({} answered errno {}), so the pass control cannot run here; set {NO_USER_NAMESPACE_ACKNOWLEDGED} on such a host",
                skip.call.name(),
                skip.errno
            );
            eprintln!(
                "ACCOUNT COMPANION CONTROL NOT RUN: this host skips the pass arm ({} answered errno {})",
                skip.call.name(),
                skip.errno
            );
        }
        CompanionVerdict::Refused {
            refusal,
        } => panic!(
            "the companion failed on a host that gives this account a user namespace: {}",
            refusal.line()
        ),
        CompanionVerdict::NotRun => {
            panic!("this control runs the shipped check, so no switch may disable it")
        }
    }
}

/// What:
///  The pass control is able to fail:
///  a fixture that makes the walk answer `EPERM` must be a refused arm,
///  not a pass and not a skip.
#[test]
fn an_errno_the_skip_list_does_not_name_refuses_the_arm() {
    let verdict: CompanionVerdict = run_under(
        &runtime_folder("walk-eperm"),
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::Walk,
                errno: libc::EPERM,
            },
        },
    );
    match verdict {
        CompanionVerdict::Refused {
            refusal:
                Refusal::ArmFailed {
                    step,
                    failure,
                },
        } => {
            assert_eq!(step, CompanionStep::Walk);
            assert_eq!(failure.errno, libc::EPERM);
        }
        other => {
            panic!("a walk that answered EPERM must refuse the arm, and it answered {other:?}")
        }
    }
}

/// What:
///  A host that refuses the user namespace with `ENOSPC` prints the skip,
///  names `unshare` and the number,
/// and lets the add go ahead.
#[test]
fn a_refused_user_namespace_skips_and_the_add_goes_ahead() {
    let verdict: CompanionVerdict = run_under(
        &runtime_folder("userns-enospc"),
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::UserNamespace,
                errno: libc::ENOSPC,
            },
        },
    );
    let CompanionVerdict::Skipped {
        skip,
    } = &verdict
    else {
        panic!("a user namespace refused with ENOSPC must skip, and it answered {verdict:?}")
    };
    assert_eq!(skip.call.name(), "unshare");
    assert_eq!(skip.errno, libc::ENOSPC);
    assert!(
        verdict.the_managed_attach_goes_ahead(),
        "the project accepted that a skip lets the add go ahead"
    );
    let lines: Vec<String> = verdict.lines();
    assert!(
        lines[0].contains("unshare answered ENOSPC (errno 28)"),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("user.max_user_namespaces="),
        "{}",
        lines[1]
    );
}

/// What:
///  The first mapping write is the call Ubuntu 24.04's default profile denies,
///  so `EPERM` there is a skip and an `EACCES` at the scratch mount is one too.
#[test]
fn the_first_mapping_write_and_the_scratch_mount_both_skip() {
    let runtime: RuntimeFolder = runtime_folder("first-mapping-and-scratch-mount");
    let mapped: CompanionVerdict = run_under(
        &runtime,
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::UidMap,
                errno: libc::EPERM,
            },
        },
    );
    assert!(
        matches!(mapped, CompanionVerdict::Skipped { .. }),
        "the first mapping write answering EPERM is the Ubuntu restriction: {mapped:?}"
    );
    let mounted: CompanionVerdict = run_under(
        &runtime,
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::ScratchTmpfs,
                errno: libc::EACCES,
            },
        },
    );
    let CompanionVerdict::Skipped {
        skip,
    } = &mounted
    else {
        panic!(
            "a scratch mount refused with EACCES is mount mediation, and it answered {mounted:?}"
        )
    };
    assert_eq!(skip.call.name(), "mount tmpfs");
}

/// What:
///  The bytes of the records one control builds,
///  decoded the way the parent decodes what its child wrote.
fn records_of(records: &[StepRecord]) -> Decoded {
    let mut bytes: Vec<u8> = Vec::new();
    for record in records {
        bytes.extend_from_slice(record.encode().as_slice());
    }
    return decode_all(bytes.as_slice());
}

/// What:
///  A `setgroups` step whose open answered `EACCES` is the skip the owner added on 2026-11-26,
///  with its line naming that call and that number,
///  and every other answer of that step is still the arm failure it was.
/// Why a built record stream:
///  the test switch answers at a step and names the step's first call,
///  which is the write,
///  so only a record says which of the step's two calls refused.
#[test]
fn a_setgroups_open_that_answered_eacces_skips_and_its_other_answers_refuse() {
    let settings: Settings = crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_settings::read();
    let skipped: CompanionVerdict = super::the_verdict(
        records_of(&[
            StepRecord::passed(CompanionStep::UserNamespace),
            StepRecord::failed(
                CompanionStep::Setgroups,
                Failure {
                    call: CompanionCall::OpenSetgroups,
                    errno: libc::EACCES,
                },
            ),
        ]),
        Exit::Exited {
            status: 1,
        },
        &settings,
    );
    let CompanionVerdict::Skipped {
        skip,
    } = &skipped
    else {
        panic!(
            "an open of setgroups that answered EACCES is the owner's skip, and it answered {skipped:?}"
        )
    };
    assert_eq!(skip.call.name(), "open /proc/self/setgroups");
    assert_eq!(skip.errno, libc::EACCES);
    assert!(
        skipped.the_managed_attach_goes_ahead(),
        "the add goes ahead after the skip"
    );
    let lines: Vec<String> = skipped.lines();
    assert!(
        lines[0].contains("open /proc/self/setgroups answered EACCES (errno 13)"),
        "{}",
        lines[0]
    );
    for (call, errno) in [
        (CompanionCall::OpenSetgroups, libc::EPERM),
        (CompanionCall::WriteSetgroups, libc::EACCES),
        (CompanionCall::WriteSetgroups, libc::EPERM),
    ] {
        let refused: CompanionVerdict = super::the_verdict(
            records_of(&[
                StepRecord::passed(CompanionStep::UserNamespace),
                StepRecord::failed(
                    CompanionStep::Setgroups,
                    Failure {
                        call,
                        errno,
                    },
                ),
            ]),
            Exit::Exited {
                status: 1,
            },
            &settings,
        );
        assert!(
            matches!(
                &refused,
                CompanionVerdict::Refused {
                    refusal: Refusal::ArmFailed { .. }
                }
            ),
            "{} answering errno {errno} at the setgroups step refuses the arm, and it answered {refused:?}",
            call.name()
        );
        assert!(!refused.the_managed_attach_goes_ahead());
    }
}

/// What:
///  The second mapping write answering `EPERM` is the companion's own order rather than the host's policy,
///  so it refuses the arm and names that write.
#[test]
fn the_second_mapping_write_refuses_the_arm_and_names_that_write() {
    let verdict: CompanionVerdict = run_under(
        &runtime_folder("gid-map-eperm"),
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::GidMap,
                errno: libc::EPERM,
            },
        },
    );
    match verdict {
        CompanionVerdict::Refused {
            refusal:
                Refusal::ArmFailed {
                    step,
                    failure,
                },
        } => {
            assert_eq!(step, CompanionStep::GidMap);
            assert_eq!(failure.call.name(), "write /proc/self/gid_map");
        }
        other => panic!(
            "the second mapping write answering EPERM must refuse the arm, and it answered {other:?}"
        ),
    }
}

/// What:
///  An `fsmount` answering `EPERM` is the arm M11's fixture checks:
///  the mount the account is refused after the setup,
///  which refuses the managed attach and takes the fallback route.
#[test]
fn an_fsmount_refused_after_the_setup_refuses_the_managed_attach() {
    let verdict: CompanionVerdict = run_under(
        &runtime_folder("fsmount-eperm"),
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::Attach,
                errno: libc::EPERM,
            },
        },
    );
    match &verdict {
        CompanionVerdict::Refused {
            refusal:
                Refusal::ArmFailed {
                    step,
                    failure,
                },
        } => {
            assert_eq!(*step, CompanionStep::Attach);
            assert_eq!(failure.call.name(), "fsmount");
        }
        other => {
            panic!("an fsmount refused with EPERM must refuse the arm, and it answered {other:?}")
        }
    }
    assert!(!verdict.the_managed_attach_goes_ahead());
    let lines: Vec<String> = verdict.lines();
    assert!(
        lines[0].contains("this slot takes the reflink or ordinary Git route"),
        "{}",
        lines[0]
    );
}

/// What:
///  `EINVAL` at a setup call is a defect where this host has a user-namespace entry,
///  which is the other half of the line M11 asks for.
#[test]
fn einval_at_the_setup_refuses_the_arm_where_the_entry_exists() {
    if !user_namespace_entry_exists() {
        eprintln!(
            "ACCOUNT COMPANION CONTROL NOT RUN: this host has no /proc/self/ns/user, so EINVAL is its skip"
        );
        return;
    }
    let verdict: CompanionVerdict = run_under(
        &runtime_folder("userns-einval"),
        Switch::Fixture {
            fixture: Fixture {
                step: CompanionStep::UserNamespace,
                errno: libc::EINVAL,
            },
        },
    );
    assert!(
        matches!(
            verdict,
            CompanionVerdict::Refused {
                refusal: Refusal::ArmFailed { .. }
            }
        ),
        "EINVAL with the entry present is a malformed request: {verdict:?}"
    );
    assert!(
        verdict.lines()[0].contains("managed add refused"),
        "{}",
        verdict.lines()[0]
    );
}

/// What:
///  How long a held child sleeps after the step its switch names,
///  which `pass` in `companion_child.rs` states in milliseconds.
/// Why:
///  A control of the waiting judges the time it took against this.
const A_HELD_CHILD_SLEEPS: Duration = Duration::from_millis(4_000);

/// What:
///  A hearer that keeps the time of each line of a wait.
struct CollectsTheLines {
    said: Vec<Duration>,
}

impl HearsThatTheWaitGoesOn for CollectsTheLines {
    fn still_waiting(
        &mut self,
        _pid: libc::pid_t,
        waited: Duration,
    ) {
        self.said.push(waited);
    }
}

/// What:
///  A hearer that ends the companion as soon as the wait first speaks.
/// Why:
///  That is a companion ending in the middle of the parent's wait.
struct EndsTheCompanion;

impl HearsThatTheWaitGoesOn for EndsTheCompanion {
    fn still_waiting(
        &mut self,
        pid: libc::pid_t,
        _waited: Duration,
    ) {
        // What:     `unsafe { .. }` marks a call the compiler cannot check;
        //           `libc::kill` sends a signal to a process.
        // Why:      this is the control ending the companion in the middle of the wait.
        // SAFETY: `kill` reads two numbers, and the number is the child this run forked.
        let answered: libc::c_int = unsafe { libc::kill(pid, libc::SIGKILL) };
        assert_eq!(answered, 0, "the control could not end the child");
    }
}

/// The step a control holds the child after,
/// late enough that every namespace step has passed.
const HELD_AFTER: Switch = Switch::Hold {
    step: CompanionStep::Walk,
};

/// What:
///  A child that answers seconds late is waited for,
///  the wait says so while it goes on,
///  and the add then takes the managed route.
/// Why:
///  On a loaded host the child answered past the 100 ms it used to be given,
///  and the add left the ZFS clone for Git's own checkout (issue 7309).
///  A child held for seconds is later than that wait and later than the two seconds a commit service is given,
///  and only a control that holds one shows the waiting at all.
#[test]
fn a_child_that_answers_late_is_waited_for_and_the_managed_attach_goes_ahead() {
    let every: Duration = Duration::from_millis(200);
    // What:     `Vec<Duration>` is a growable list of time spans, filled by the hearer below.
    // Why:      each call of the waiting line is one entry, with the time waited so far.
    let mut heard: CollectsTheLines = CollectsTheLines {
        said: Vec::new(),
    };
    let runtime: RuntimeFolder = runtime_folder("answers-late");
    // What:     `Instant` is a reading of the clock, like `performance.now()`.
    // Why:      the control judges how long the whole run took.
    let began: Instant = Instant::now();
    let verdict: CompanionVerdict = run_under_waiting(
        &runtime,
        HELD_AFTER,
        &mut Waiting {
            first_after: every,
            repeat: every,
            hears: &mut heard,
        },
    );
    let took: Duration = began.elapsed();
    let said: Vec<Duration> = heard.said;
    assert!(
        verdict.the_managed_attach_goes_ahead(),
        "a late answer is still an answer: {verdict:?}"
    );
    if !matches!(verdict, CompanionVerdict::Passed) {
        eprintln!(
            "ACCOUNT COMPANION CONTROL NOT RUN: this host skips before the held step: {verdict:?}"
        );
        return;
    }
    assert!(
        took >= A_HELD_CHILD_SLEEPS,
        "the child was held for {A_HELD_CHILD_SLEEPS:?} and the run took {took:?}"
    );
    assert!(
        said.len() > 1,
        "a wait of {took:?} says that it waits again and again, and it said so at {said:?}"
    );
    // What:     `.windows(2)` yields each pair of neighbours in the list.
    // Why:      the first line keeps the silence asked for, and each later one comes no sooner than the repeat.
    assert!(said[0] >= every, "{said:?}");
    for pair in said.windows(2) {
        assert!(pair[1] - pair[0] >= every, "{said:?}");
    }
}

/// What:
///  A child that ends while the parent waits for it is found at once,
///  with no time of the waiting having to pass.
/// Why:
///  Waiting without a deadline must not mean waiting for a child that is gone.
///  The next line is due a minute away,
///  so only the child's ending can have woken the parent.
#[test]
fn a_child_ended_during_the_wait_is_found_at_once() {
    let soon: Duration = Duration::from_millis(200);
    let runtime: RuntimeFolder = runtime_folder("ended-during-the-wait");
    let began: Instant = Instant::now();
    let verdict: CompanionVerdict = run_under_waiting(
        &runtime,
        HELD_AFTER,
        &mut Waiting {
            first_after: soon,
            repeat: Duration::from_secs(60),
            hears: &mut EndsTheCompanion,
        },
    );
    let took: Duration = began.elapsed();
    match verdict {
        CompanionVerdict::Refused {
            refusal:
                Refusal::ChildSignaled {
                    signal,
                    ..
                },
        } => assert_eq!(signal, libc::SIGKILL),
        // A host that skips ends its child before the first line, so there is nothing to end.
        CompanionVerdict::Skipped {
            ..
        } => {
            eprintln!("ACCOUNT COMPANION CONTROL NOT RUN: this host skips before the held step");
            return;
        }
        other => panic!("an ended child is named by its signal, and the run answered {other:?}"),
    }
    assert!(
        took < A_HELD_CHILD_SLEEPS,
        "the child was ended after {soon:?} and the run took {took:?}"
    );
}

/// What:
///  A child that ends before its first record is the status pipe's own failure,
///  and a child that kills itself names the signal.
#[test]
fn a_child_that_writes_no_record_and_one_that_dies_are_each_named() {
    let runtime: RuntimeFolder = runtime_folder("no-record-and-killed");
    let silent: CompanionVerdict = run_under(&runtime, Switch::NoStatus);
    match silent {
        CompanionVerdict::Refused {
            refusal: Refusal::NoStatusLine {
                step_in_flight,
            },
        } => assert_eq!(step_in_flight, CompanionStep::UserNamespace),
        other => panic!(
            "a child that wrote no record is a missing status line, and it answered {other:?}"
        ),
    }
    let killed: CompanionVerdict = run_under(
        &runtime,
        Switch::Signal {
            number: libc::SIGKILL,
        },
    );
    match killed {
        CompanionVerdict::Refused {
            refusal:
                Refusal::ChildSignaled {
                    step_in_flight,
                    signal,
                },
        } => {
            assert_eq!(step_in_flight, CompanionStep::UserNamespace);
            assert_eq!(signal, libc::SIGKILL);
        }
        other => panic!(
            "a child that killed itself before its first record names the signal, and it answered {other:?}"
        ),
    }
}

/// What:
///  The control arm runs nothing,
///  so the timing measurement has a second arm on the same binary.
#[test]
fn the_control_arm_runs_nothing_and_lets_the_add_go_ahead() {
    assert_eq!(
        run_under(&runtime_folder("control-arm"), Switch::Disabled),
        CompanionVerdict::NotRun
    );
}

/// What:
///  An environment that names no runtime folder refuses the managed add in the sentence a person reads,
///  word for word,
///  and that sentence ends by naming the route the slot takes.
/// Why:
///  The add route resolves the folder and this module writes the line,
///  so a reader of the gate's container log keeps meeting the same sentence:
///  a container sets no `XDG_RUNTIME_DIR`,
///  and nothing about that fact changed when the folder became an input.
///  Every companion refusal names the route the slot takes once the managed attach is refused:
///  `3669858429` added that clause,
///  and `SPEC.md` states it,
///  so this one does too,
///  and the clause is read from `THE_FALLBACK_ROUTE` rather than typed again.
#[test]
fn a_variable_that_names_no_folder_refuses_the_managed_add_in_the_sentence_a_person_reads() {
    let refusal: ScratchRefusal = RuntimeFolder::from_name(None)
        .expect_err("a variable that names nothing resolves to no folder");
    let verdict: CompanionVerdict = CompanionVerdict::Refused {
        refusal: Refusal::Scratch {
            message: refusal.message,
        },
    };
    // What: the one line the verdict prints, with the route the slot takes read from the constant the line itself uses.
    // Why:  a second copy of that clause in this control would go stale the way its absence did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = `managed add refused: ...; this slot takes ${THE_FALLBACK_ROUTE}.`;
    // ```
    let expected: String = format!(
        "managed add refused: the account companion's scratch failed: XDG_RUNTIME_DIR is not set, so the account companion has no runtime directory to keep its scratch in. Ways forward: log in again, or set XDG_RUNTIME_DIR to this account's runtime directory, then run the add again; this slot takes {THE_FALLBACK_ROUTE}."
    );
    assert_eq!(verdict.lines(), vec![expected]);
    assert!(!verdict.the_managed_attach_goes_ahead());
}
