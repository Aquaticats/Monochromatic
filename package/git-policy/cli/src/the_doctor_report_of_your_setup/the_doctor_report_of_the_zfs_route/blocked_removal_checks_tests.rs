//! What:
//!  Controls of one clone's blocked-removal line:
//!  nothing pending,
//!  an intent with no plan,
//!  a plan no holder blocks,
//!  a holder,
//!  a scan that could not read every task,
//!  the caller's own session among the holders,
//!  the forced arm before and after its measurement,
//!  the snapshots already destroyed,
//!  and the way back to the files before any destruction,
//!  with a slot a shell would split or read as an option.
//! Why:
//!  A person who meets a blocked removal needs the loss,
//!  the holders and the one thing that may end them,
//!  including a process from the caller's own session,
//!  so each arm is shown with the words it must print.
//!  A person whose removal was killed with only an intent standing needs
//!  their folder back to read it,
//!  so the line names the guarded cancel command before it names a removal
//!  that destroys,
//!  and the command it prints has to be one a shell hands the program as the
//!  slot it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkBlockedRemoval(facts)).toMatchObject({ kind: 'finding', field: 'removal' });
//! ```

use super::{
    BlockedRemovalFacts,
    check_blocked_removal,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::holder_checks::{
    HolderFacts,
    NamespaceHold,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::removal_plan_checks::RecordedSnapshot;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;
/// The run that asks a real shell what a printed command's words are,
/// and ends it at a ceiling of this control's own.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::PathBuf;

/// The slot these controls are about.
const SLOT: &str = "topic";

/// The clone these controls are about.
const CLONE: &str = "tank/wt/fix-flaky-test";

/// The intent nonce the removal wrote.
const NONCE: &str = "0123456789abcdef0123456789abcdef";

/// The words a printed cancel command opens with,
/// which the slot is an operand of.
const THE_CANCEL_COMMAND: &str = "git monochromatic-git-policy-cli cancel-worktree-removal ";

/// How long a control gives the shell it starts to read a printed command.
/// Why:
///  A `printf` of a few bytes answers in milliseconds,
///  and a shell that has not answered in this long is a child the control would
///  otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_CEILING = Duration.seconds(20);
/// ```
const WORDS_CEILING: std::time::Duration = std::time::Duration::from_secs(20);

/// One name the plan recorded.
fn recorded(
    name: &str,
    outcome: SnapshotOutcome,
) -> RecordedSnapshot {
    return RecordedSnapshot {
        name: String::from(name),
        guid: DatasetGuid::parse("21").expect("a canonical GUID"),
        outcome,
        attempt: 1,
        errno: None,
    };
}

/// What:
///  The words a POSIX shell reads from a printed command's text,
///  each its own list of bytes.
/// Why:
///  The command is one a person pastes,
///  so the words that pasted line hands the program are what settles whether
///  the slot survived,
///  and `bash` answers here because it is the shell the crate's own quoting was
///  measured in
///  (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsAShellReads = (command: string): Buffer[] => bash(['-c', `printf '%s\\0' ${command}`]).split(NUL);
/// ```
fn words_a_shell_reads(command: &str) -> Vec<Vec<u8>> {
    // What: the script that asks the shell to write each word followed by a NUL byte, so the words need no parsing.
    // Why:  splitting that output at the NUL bytes is exactly what a program would be handed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\\0' ${command}`;
    // ```
    let script: String = format!("printf '%s\\0' {command}");
    // What: a command naming the program to start and the words it is given; nothing has run yet.
    // Why:  the words have to come back from a shell rather than from the printer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = new Command('bash', ['-c', script]);
    // ```
    let mut shell: std::process::Command = std::process::Command::new("bash");
    shell.arg("-c").arg(script.as_str());
    // What: the shell run to its end within this control's ceiling, with both streams kept.
    // Why:  a shell that never answers would hold the run, and its own bytes are what the words are read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputWithinBound(shell, WORDS_CEILING);
    // ```
    let output: std::process::Output =
        output_of_within_bound(&mut shell, WORDS_CEILING).expect("bash answers within the ceiling");
    assert!(
        output.status.success(),
        "{command} is no command text bash reads: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What: one list of bytes per word, split at the NUL bytes the script wrote between them.
    // Why:  an empty tail follows the last NUL, and a word of a command is never empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = output.stdout.split(0).filter((word) => word.length > 0);
    // ```
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in output.stdout.split(|byte: &u8| {
        return *byte == 0;
    }) {
        if word.is_empty() {
            continue;
        }
        words.push(word.to_vec());
    }
    return words;
}

/// The scan's answer with one holder.
fn one_holder() -> HolderFacts {
    return HolderFacts {
        clone: String::from(CLONE),
        holders: vec![NamespaceHold {
            namespace: String::from("mnt:[4026532001]"),
            representative_pid: 4242,
            source: String::from(CLONE),
            mount_point: PathBuf::from("/home/u/repo/.claude/worktrees/topic"),
        }],
        incomplete: Vec::new(),
    };
}

/// The facts of a blocked removal.
fn facts(
    recorded_names: Vec<RecordedSnapshot>,
    holders: HolderFacts,
) -> BlockedRemovalFacts {
    return BlockedRemovalFacts {
        slot: String::from(SLOT),
        clone: String::from(CLONE),
        intent: Some(String::from(NONCE)),
        plan_stands: !recorded_names.is_empty(),
        recorded: recorded_names,
        holders,
        in_the_callers_session: Vec::new(),
        the_forced_arm_is_measured: false,
    };
}

/// Nothing pending passes,
/// and says nothing is blocked and nothing is to cancel.
#[test]
fn nothing_pending_passes() {
    let mut held: BlockedRemovalFacts = facts(
        Vec::new(),
        HolderFacts {
            clone: String::from(CLONE),
            holders: Vec::new(),
            incomplete: Vec::new(),
        },
    );
    held.intent = None;
    held.plan_stands = false;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Pass {
        detail,
    } = answer
    else {
        panic!("nothing pending passes: {answer:?}");
    };
    assert!(detail.contains("no removal is pending"), "{detail}");
}

/// A plan whose first write recorded no snapshot line still stands,
/// so a holder blocks it and the line never calls it an intent with nothing
/// behind it.
#[test]
fn a_plan_with_no_snapshot_line_still_stands() {
    let mut held: BlockedRemovalFacts = facts(Vec::new(), one_holder());
    held.plan_stands = true;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a holder blocks a plan with no lines: {answer:?}");
    };
    assert_eq!(field, "removal");
    assert!(detail.contains("nothing is lost yet"), "{detail}");
}

/// An intent with no plan is a finding naming the nonce.
#[test]
fn an_intent_without_a_plan_is_a_finding() {
    let mut held: BlockedRemovalFacts = facts(
        Vec::new(),
        HolderFacts {
            clone: String::from(CLONE),
            holders: Vec::new(),
            incomplete: Vec::new(),
        },
    );
    held.plan_stands = false;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("an intent without a plan is a finding: {answer:?}");
    };
    assert_eq!(field, "intent");
    assert!(detail.contains(NONCE), "{detail}");
    assert!(
        detail.contains("no destruction plan was written"),
        "{detail}"
    );
    assert!(
        detail.contains(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::THE_REMOVALS_WORDS),
        "{detail}"
    );
}

/// The intent-without-plan line names the guarded way back to the files,
/// and names it before the removal that destroys.
#[test]
fn an_intent_with_no_plan_names_the_way_back_before_the_destruction() {
    let mut held: BlockedRemovalFacts = facts(
        Vec::new(),
        HolderFacts {
            clone: String::from(CLONE),
            holders: Vec::new(),
            incomplete: Vec::new(),
        },
    );
    held.plan_stands = false;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        detail,
        ..
    } = answer
    else {
        panic!("an intent without a plan is a finding: {answer:?}");
    };
    // What: where the line first names the cancel command a person runs to get the folder back.
    // Why:  the state a killed removal leaves is one a person reads their files through, so the way back has to be there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wayBack = detail.indexOf(THE_CANCEL_COMMAND);
    // ```
    let way_back: usize = detail
        .find(THE_CANCEL_COMMAND)
        .unwrap_or_else(|| panic!("the way back names the cancel command: {detail}"));
    // What: where the line first names the removal that destroys the clone and its snapshots.
    // Why:  a reader meets a guarded way back before being offered destruction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destruction = detail.indexOf('git worktree remove');
    // ```
    let destruction: usize = detail
        .find("git worktree remove")
        .unwrap_or_else(|| panic!("the line names the removal that destroys: {detail}"));
    assert!(
        way_back < destruction,
        "the way back comes before the destructive removal: {detail}"
    );
    assert!(detail.contains("restores none of them"), "{detail}");
    assert!(detail.contains("ends no holder"), "{detail}");
    assert!(detail.contains("refuses"), "{detail}");
}

/// A slot a shell would split, expand or read as an option reaches the cancel
/// command as the one name it is,
/// after the mark that ends the command's options.
#[test]
fn a_slot_a_shell_would_split_or_read_as_an_option_reaches_the_way_back_as_one_word() {
    for slot in [SLOT, "fix-$(x)", "it's-fine", "-rf"] {
        let mut held: BlockedRemovalFacts = facts(
            vec![recorded(
                "tank/wt/fix-flaky-test@own",
                SnapshotOutcome::Planned,
            )],
            one_holder(),
        );
        held.slot = String::from(slot);
        let answer: CheckOutcome = check_blocked_removal(&held);
        let CheckOutcome::Finding {
            detail,
            ..
        } = answer
        else {
            panic!("a holder is a finding: {answer:?}");
        };
        // What: where the printed command opens inside the line.
        // Why:  the operand this control judges is the one a person copies out of the printed text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = detail.indexOf(THE_CANCEL_COMMAND);
        // ```
        let start: usize = detail
            .find(THE_CANCEL_COMMAND)
            .unwrap_or_else(|| panic!("the way back names the cancel command: {detail}"));
        // What: the line from the command's own first word to the backtick that closes it.
        // Why:  the command text is delimited by the ticks the sentence puts around it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = detail.slice(start, detail.indexOf('`', start));
        // ```
        let rest: &str = &detail[start..];
        let end: usize = rest.find('`').expect("the command closes its own ticks");
        // What: the operand alone, which is every byte after the program's name and its word.
        // Why:  a person pastes one line, so the operand's own spelling is the whole of what this control asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const operand = rest.slice(0, end).slice(THE_CANCEL_COMMAND.length);
        // ```
        let operand: &str = rest[..end]
            .strip_prefix(THE_CANCEL_COMMAND)
            .expect("the command follows its program and word");
        // What: the words a shell hands the program for that operand, which must be the mark and then the slot.
        // Why:  a split or an expanded slot changes the folder the command reads, and a slot read as an option is no slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(wordsAShellReads(operand)).toEqual([Buffer.from('--'), Buffer.from(slot)]);
        // ```
        assert_eq!(
            words_a_shell_reads(operand),
            vec![b"--".to_vec(), slot.as_bytes().to_vec()],
            "the shell reads the operand as the mark and the slot `{slot}`: {detail}"
        );
    }
}

/// The blocked line's way back arrives before either forced arm,
/// so a reader meets cancellation before destruction.
#[test]
fn the_blocked_lines_way_back_comes_before_the_forced_arm() {
    for measured in [false, true] {
        let mut held: BlockedRemovalFacts = facts(
            vec![recorded(
                "tank/wt/fix-flaky-test@own",
                SnapshotOutcome::Planned,
            )],
            one_holder(),
        );
        held.the_forced_arm_is_measured = measured;
        let answer: CheckOutcome = check_blocked_removal(&held);
        let CheckOutcome::Finding {
            detail,
            ..
        } = answer
        else {
            panic!("a holder is a finding: {answer:?}");
        };
        // What: where the line names cancellation, and where it names the removal that does not cancel.
        // Why:  the forced arm is the destructive path, so the way back has to arrive first in the measured arm and the unmeasured one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(detail.indexOf(THE_CANCEL_COMMAND)).toBeLessThan(detail.indexOf('Without `--force`'));
        // ```
        let way_back: usize = detail
            .find(THE_CANCEL_COMMAND)
            .unwrap_or_else(|| panic!("the way back names the cancel command: {detail}"));
        let unforced: usize = detail
            .find("Without `--force`")
            .unwrap_or_else(|| panic!("the line names the unforced removal: {detail}"));
        assert!(
            way_back < unforced,
            "the way back comes before the forced arm (measured: {measured}): {detail}"
        );
        assert!(
            detail.contains("puts the clone back at its slot"),
            "{detail}"
        );
    }
}

/// A plan no holder blocks passes,
/// so the plan's own line carries the in-flight state.
#[test]
fn a_plan_without_a_holder_passes() {
    let held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        HolderFacts {
            clone: String::from(CLONE),
            holders: Vec::new(),
            incomplete: Vec::new(),
        },
    );
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Pass {
        detail,
    } = answer
    else {
        panic!("a plan without a holder passes: {answer:?}");
    };
    assert!(detail.contains("not blocked by a holder"), "{detail}");
}

/// A holder is a finding naming the namespace and the task,
/// the loss,
/// the objects that stand,
/// and the self-cancelling removal.
#[test]
fn a_holder_is_a_finding_naming_the_loss_and_the_holder() {
    let held: BlockedRemovalFacts = facts(
        vec![
            recorded("tank/wt/fix-flaky-test@own", SnapshotOutcome::Destroyed),
            recorded("tank/wt/fix-flaky-test@late", SnapshotOutcome::Planned),
        ],
        one_holder(),
    );
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        field,
        detail,
    } = answer
    else {
        panic!("a holder is a finding: {answer:?}");
    };
    assert_eq!(field, "removal");
    assert!(detail.contains("mnt:[4026532001]"), "{detail}");
    assert!(detail.contains("4242"), "{detail}");
    assert!(detail.contains(NONCE), "{detail}");
    assert!(
        detail.contains("1 snapshot(s) are recorded as destroyed"),
        "{detail}"
    );
    assert!(detail.contains("tank/wt/fix-flaky-test@own"), "{detail}");
    assert!(detail.contains("tank/wt/fix-flaky-test@late"), "{detail}");
    assert!(detail.contains("cancels itself"), "{detail}");
    assert!(detail.contains("has no measurement yet"), "{detail}");
    assert!(detail.contains("cancel-worktree-removal"), "{detail}");
    assert!(detail.contains("restores none of them"), "{detail}");
    assert!(detail.contains("ends no holder"), "{detail}");
    assert!(
        !detail.contains("not part of this release"),
        "the command this release's grammar admits is not called absent: {detail}"
    );
}

/// A scan that could not read every task leaves the blocked state unproved.
#[test]
fn an_incomplete_scan_is_unknown() {
    let held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        HolderFacts {
            clone: String::from(CLONE),
            holders: Vec::new(),
            incomplete: vec![String::from("task 90's namespace link is unreadable")],
        },
    );
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Unknown {
        reason,
    } = answer
    else {
        panic!("an incomplete scan is unknown: {answer:?}");
    };
    assert!(reason.contains("task 90"), "{reason}");
    assert!(reason.contains("unproved"), "{reason}");
}

/// A session match alone cannot tell whether a second force can stop this holder.
#[test]
fn the_report_does_not_promise_to_spare_the_callers_whole_session() {
    let mut held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        one_holder(),
    );
    held.in_the_callers_session = vec![4242];
    held.the_forced_arm_is_measured = true;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        detail,
        ..
    } = answer
    else {
        panic!("a holder is a finding: {answer:?}");
    };
    assert!(detail.contains("4242"), "{detail}");
    assert!(
        !detail.contains("never ends the caller or its session"),
        "{detail}"
    );
    assert!(detail.contains("leave the folder"), "{detail}");
    assert!(detail.contains("including your shell"), "{detail}");
}

/// The forced arm's words change when its measurement lands,
/// and nothing before it offers the arm.
#[test]
fn the_forced_arm_is_offered_only_once_it_is_measured() {
    let mut held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        one_holder(),
    );
    held.the_forced_arm_is_measured = true;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        detail,
        ..
    } = answer
    else {
        panic!("a holder is a finding: {answer:?}");
    };
    assert!(
        detail.contains("One `--force` does not stop processes"),
        "{detail}"
    );
    assert!(detail.contains("`--force --force` can stop"), "{detail}");
    assert!(detail.contains("including your shell"), "{detail}");
    assert!(!detail.contains("has no measurement yet"), "{detail}");
}

/// A plan that recorded no destroyed name says nothing is lost yet.
#[test]
fn a_plan_with_no_destroyed_name_says_nothing_is_lost() {
    let held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        one_holder(),
    );
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        detail,
        ..
    } = answer
    else {
        panic!("a holder is a finding: {answer:?}");
    };
    assert!(detail.contains("nothing is lost yet"), "{detail}");
}

/// A blocked removal with no intent of the clone's own says so,
/// rather than leaving the property out.
#[test]
fn a_missing_intent_is_named() {
    let mut held: BlockedRemovalFacts = facts(
        vec![recorded(
            "tank/wt/fix-flaky-test@own",
            SnapshotOutcome::Planned,
        )],
        one_holder(),
    );
    held.intent = None;
    let answer: CheckOutcome = check_blocked_removal(&held);
    let CheckOutcome::Finding {
        detail,
        ..
    } = answer
    else {
        panic!("a holder is a finding: {answer:?}");
    };
    assert!(detail.contains("No `unmount` intent"), "{detail}");
}
