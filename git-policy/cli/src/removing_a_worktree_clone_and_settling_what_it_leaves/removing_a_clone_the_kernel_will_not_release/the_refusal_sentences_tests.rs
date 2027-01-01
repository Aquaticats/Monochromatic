//! What:
//!  Controls for the printed refusal sentences:
//!  each names the slot as a shell word,
//!  each says what was not changed,
//!  the namespace sentence says leaving the folder is not enough,
//!  the locked sentence gives the stop command only where the removal may not stop the unit itself,
//!  and the control-group sentence names what its read found,
//!  once for each cause,
//!  and cannot be rewritten by a name it shows.
//! Why:
//!  A person's next act is decided by these sentences,
//!  so each of the design's sentences must be whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(aLockedHolder(...)).toContain('systemctl --user stop');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::{
    TheHolder,
    WhatTheRemovalHasChanged,
    WhyNotStopped,
    a_holder_that_would_not_end,
    a_locked_holder,
    caller_holds_in_its_working_directory,
    the_callers_namespace_holds,
    the_refusal_text,
    what_the_removal_has_changed,
    why_no_count_ends_it,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    expect_words,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::NoUnitNamesThisCommand;

/// A slot with a space in it,
/// so the quoting is shown rather than assumed.
const A_SLOT: &ControlHome = &ControlHome::named("user", "work/.claude/worktrees/a slot");

/// What:
///  A command name that would rewrite the sentence showing it,
///  one shape for each thing a name can do to a line:
///  the parenthesis that closes the wrapping,
///  a backslash,
///  an escape that moves the cursor and erases the line,
///  a line feed that starts a line this program never wrote,
///  a right-to-left override that reorders the words,
///  and a Unicode line separator.
/// Why:
///  A process names itself with these bytes,
///  so a sentence that prints the name as the kernel holds it is a sentence that program wrote part of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_NAME_THAT_WOULD_REWRITE_THE_LINE = 'x) \\ \u001b[2K\n\u202e\u2028';
/// ```
const A_NAME_THAT_WOULD_REWRITE_THE_LINE: &str = "x) \\ \u{1b}[2K\n\u{202e}\u{2028}";

/// What:
///  A name this program's own text is,
///  with no shape a line would act on.
/// Why:
///  The control compares the hostile name's sentence with this one's,
///  so each thing it asserts on is the difference the name makes and not a figure the control wrote down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PLAIN_NAME = 'zsh';
/// ```
const A_PLAIN_NAME: &str = "zsh";

/// What:
///  The process number the two sentences below name.
/// Why:
///  A number the sentence prints is the same with either name,
///  so the expected line is built from this and from the shown name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PID = 4321;
/// ```
const A_PID: i32 = 4321;

/// What:
///  The unit the sentences below name as the one whose tasks the removal never ends.
/// Why:
///  The sentences print the unit's name as one shell word,
///  so the expected line is built from this and not from a name a sentence wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_UNIT = 'run-p498459-i546234.scope';
/// ```
const A_UNIT: &str = "run-p498459-i546234.scope";

/// What:
///  The reason each half of the never-end set gives,
///  and the halves no force count ends say so rather than asking a person to leave a folder.
/// Why:
///  A person's next act differs by half:
///  a task of their own unit is one they can end,
///  and the manager and the first process are not theirs to end at all,
///  so a sentence that offered to end them would send them at the machine.
#[test]
fn each_half_of_the_set_gives_its_own_reason() {
    let a_task: String = why_no_count_ends_it(SparedBy::Caller, A_UNIT);
    assert!(a_task.contains("which runs the removal"), "{a_task}");
    let beside_the_unit: String = why_no_count_ends_it(SparedBy::AboveTheRequesterUnit, A_UNIT);
    assert!(
        beside_the_unit.contains("this account's own user manager"),
        "{beside_the_unit}"
    );
    assert!(
        beside_the_unit.contains("no force count ends it"),
        "{beside_the_unit}"
    );
    let the_first: String = why_no_count_ends_it(SparedBy::TheFirstProcess, A_UNIT);
    assert!(
        the_first.contains("the first process of the machine"),
        "{the_first}"
    );
    assert!(!the_first.contains("Leave the folder"), "{the_first}");
    for (what, reason) in [
        ("a task of the unit", a_task),
        ("a half no count ends", beside_the_unit),
        ("the first process", the_first),
    ] {
        assert!(!reason.contains('\n'), "{what} is one line");
    }
}

#[test]
fn a_protected_working_directory_sentence_names_the_process_and_the_one_way_out() {
    let text: String =
        caller_holds_in_its_working_directory(A_SLOT, 4321, "zsh", SparedBy::RequesterUnit, A_UNIT);
    assert!(
        text.starts_with(
            format!(
                "the clone at '{}' is held by the processes a removal never ends",
                A_SLOT
            )
            .as_str()
        ),
        "the slot is one shell word, and it reads {text}"
    );
    assert!(text.contains("process 4321 (zsh) holds it in its working directory, and "));
    assert!(
        text.contains("this command may not end the job that asked it"),
        "the reason names the unit's tasks, and it reads {text}"
    );
    assert!(text.contains("Nothing was moved, unmounted or destroyed: the clone, its snapshots and the Git registration are as they were, and the folder is still mounted."));
    assert!(text.contains("Leave the folder (end that job, or run the command from another shell) and run the removal again."));
}

#[test]
fn the_namespace_sentence_says_leaving_the_folder_is_not_enough() {
    let text: String = the_callers_namespace_holds(
        A_SLOT,
        "mnt:[4026532001]",
        control_home("user", "work/one"),
        77,
        4321,
        "zsh",
        SparedBy::RequesterUnit,
        A_UNIT,
    );
    assert!(
        text.contains(
            format!(
                "mount namespace mnt:[4026532001] keeps a copy at '{}' (mount 77)",
                control_home("user", "work/one")
            )
            .as_str()
        )
    );
    assert!(
        text.contains("Leaving the folder does not release a namespace's copy"),
        "and it reads {text}"
    );
    assert!(text.contains("Nothing was moved, unmounted or destroyed"));
}

/// What:
///  How many parentheses `text` writes as its own,
///  which is every `)` an escape does not carry.
/// Why:
///  A count of `)` counts the ones inside the escape too,
///  so a name holding `)` would look like the sentence wrote one more;
///  this walks the escapes and counts only the parentheses the sentence wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parenthesesTheTextWrites(text: string): number {
///   let count = 0;
///   for (let at = 0; at < text.length; at += 1) {
///     if (text[at] !== '\\') { if (text[at] === ')') count += 1; continue; }
///     at += text[at + 1] === 'u' ? text.indexOf('}', at) - at : 1;
///   }
///   return count;
/// }
/// ```
fn parentheses_the_text_writes(text: &str) -> usize {
    let characters: Vec<char> = text.chars().collect();
    let mut count: usize = 0;
    let mut at: usize = 0;
    while at < characters.len() {
        let character: char = characters[at];
        if character != '\\' {
            if character == ')' {
                count += 1;
            }
            at += 1;
            continue;
        }
        // What: where this escape ends, which is past its brace for `\u{..}` and two characters otherwise.
        // Why:  the characters inside an escape are the name's, not the sentence's own punctuation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at += characters[at + 1] === 'u' ? characters.indexOf('}', at) - at + 1 : 2;
        // ```
        let escape_ends: usize = if characters.get(at + 1) == Some(&'u') {
            let closing: Option<usize> = characters
                .iter()
                .enumerate()
                .skip(at)
                .find(|(_, found)| return **found == '}')
                .map(|(found_at, _)| return found_at);
            closing.map_or(characters.len(), |found_at| return found_at + 1)
        } else {
            at + 2
        };
        at = escape_ends;
    }
    return count;
}

/// What:
///  Whether `hostile` shows `name` through the escape,
///  and holds nothing else the name brought:
///  no line of its own,
///  no control character,
///  no bidirectional control,
///  no raw line separator,
///  and no parenthesis that closes the wrapping early.
/// Why:
///  Every assertion is the difference from `plain`,
///  the same sentence with a name of this program's own text,
///  so a control that passes says the hostile name changed nothing a person could act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyTheShownNameDiffers(plain: string, hostile: string, shown: string): void {
///   expect(hostile).toContain(`(${shown})`);
///   expect(hostile.split('\n').length).toBe(plain.split('\n').length);
///   expect(controlCharacters(hostile)).toBe(controlCharacters(plain));
///   expect(hostile).not.toContain('\u202e');
///   expect(hostile).not.toContain('\u2028');
///   expect(parenthesesTheTextWrites(hostile)).toBe(parenthesesTheTextWrites(plain));
/// }
/// ```
fn only_the_shown_name_differs(
    plain: &str,
    hostile: &str,
    shown: &str,
) {
    assert!(
        hostile.contains(format!("({shown})").as_str()),
        "the name is shown through the escape the sentence uses: {shown:?} in {hostile:?}"
    );
    assert_eq!(
        hostile.lines().count(),
        plain.lines().count(),
        "a line feed inside the name starts no line of the sentence: {hostile:?}"
    );
    assert_eq!(
        hostile
            .chars()
            .filter(|character| return character.is_control())
            .count(),
        plain
            .chars()
            .filter(|character| return character.is_control())
            .count(),
        "the only control characters are the sentence's own line ends: {hostile:?}"
    );
    assert!(
        !hostile.contains('\u{202e}') && !hostile.contains('\u{2028}'),
        "a bidirectional control and a line separator come back spelled out: {hostile:?}"
    );
    assert_eq!(
        parentheses_the_text_writes(hostile),
        parentheses_the_text_writes(plain),
        "a parenthesis inside the name cannot close the parentheses around it: {hostile:?}"
    );
}

/// The name in the sentence about a holder in the caller's working directory is escaped,
/// so it cannot close the sentence's parenthesis,
/// start a line,
/// or reorder or erase what a person reads.
#[test]
fn a_name_in_the_protected_set_sentence_cannot_rewrite_its_line() {
    let plain: String = caller_holds_in_its_working_directory(
        A_SLOT,
        A_PID,
        A_PLAIN_NAME,
        SparedBy::RequesterUnit,
        A_UNIT,
    );
    let hostile: String = caller_holds_in_its_working_directory(
        A_SLOT,
        A_PID,
        A_NAME_THAT_WOULD_REWRITE_THE_LINE,
        SparedBy::RequesterUnit,
        A_UNIT,
    );
    let shown: String = shown_so_it_cannot_rewrite_the_line(
        A_NAME_THAT_WOULD_REWRITE_THE_LINE,
        TheWrappingAroundTheName::Parentheses,
    );
    assert!(
        hostile.contains(
            format!("process {A_PID} ({shown}) holds it in its working directory, and ").as_str()
        ),
        "the sentence names the process and shows its name escaped, and it reads {hostile}"
    );
    only_the_shown_name_differs(plain.as_str(), hostile.as_str(), shown.as_str());
}

/// The name in the sentence about the caller's namespace is escaped for the same reason,
/// and the line that holds it is the sentence's own line.
#[test]
fn a_name_in_the_namespace_sentence_cannot_rewrite_its_line() {
    let plain: String = the_callers_namespace_holds(
        A_SLOT,
        "mnt:[4026532001]",
        control_home("user", "work/one"),
        77,
        A_PID,
        A_PLAIN_NAME,
        SparedBy::RequesterUnit,
        A_UNIT,
    );
    let hostile: String = the_callers_namespace_holds(
        A_SLOT,
        "mnt:[4026532001]",
        control_home("user", "work/one"),
        77,
        A_PID,
        A_NAME_THAT_WOULD_REWRITE_THE_LINE,
        SparedBy::RequesterUnit,
        A_UNIT,
    );
    let shown: String = shown_so_it_cannot_rewrite_the_line(
        A_NAME_THAT_WOULD_REWRITE_THE_LINE,
        TheWrappingAroundTheName::Parentheses,
    );
    assert!(
        hostile.contains(format!("process {A_PID} ({shown}) holds it there, where ").as_str()),
        "the sentence names the process and shows its name escaped, and it reads {hostile}"
    );
    only_the_shown_name_differs(plain.as_str(), hostile.as_str(), shown.as_str());
}

#[test]
fn an_unendable_sentence_carries_the_reason_and_what_was_left() {
    let text: String = a_holder_that_would_not_end(
        A_SLOT,
        "mount namespace mnt:[7] could not be entered.",
        "the parent of mnt:[9] is a slave and one directory was removed.",
    );
    assert!(
        text.starts_with(
            format!(
                "the removal of '{}' was asked to end the holders and could not.",
                A_SLOT
            )
            .as_str()
        )
    );
    assert!(text.contains("could not be entered."));
    assert!(text.contains("one directory was removed."));
    assert!(
        text.ends_with("Nothing was destroyed after that point.\n"),
        "and it reads {text}"
    );
}

/// What:
///  The clause a removal that has already unmounted the clone prints names the cancel command so that
///  pasting it hands the wrapper the mark and then the slot as one word,
///  whatever the slot is called.
/// Why:
///  This clause is read at every stop after the plan,
///  and a slot may hold a space,
///  a `$`,
///  a `;` or a quote,
///  and it may begin with a dash.
///  Quoting settles which words reach the program,
///  and the mark settles what the program does with a word that begins with a dash
///  (`checking_the_source_tree_against_the_rules/every_printed_command_ends_its_options_first_tests.rs`,
///  and the second-pass read of `0.6.1-alpha.60` of 2026-12-02,
///  finding L2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const slot of ['-rf', 'a slot; id']) expect(wordsOf(cancelCommandOf(whatTheRemovalHasChanged(slot, TheCloneLeftItsSlotAndAPlanStands)))).toEqual(theCancelWordsOfASlot(slot));
/// ```
#[test]
fn the_clause_after_the_plan_prints_the_cancel_command_with_its_mark_and_its_slot_as_one_word() {
    for slot in ["-rf", "a slot; id", "it's"] {
        let clause: String = what_the_removal_has_changed(
            slot,
            WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
        );
        // What: the one command of that clause a person pastes, from its first word to the backtick that closes it.
        // Why:  the clause names no other command, and this reads the bytes of the one the finding is about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = cancelCommandOf(clause);
        // ```
        let command: String = command_of(
            clause.as_str(),
            "git monochromatic-git-policy-cli cancel-worktree-removal",
        );
        // What: the words a shell gives the wrapper for that command, compared with the mark and the slot's own bytes.
        // Why:  a slot that begins with a dash is an option without the mark, and one with a space is several words
        //       without the quoting, so both halves the sentence needs are asserted at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(wordsAre(command, ['git', 'monochromatic-git-policy-cli', 'cancel-worktree-removal', '--', slot])).toBeUndefined();
        // ```
        let mut expected: Vec<Vec<u8>> = Vec::new();
        for word in [
            "git",
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            "--",
        ] {
            expected.push(word.as_bytes().to_vec());
        }
        expected.push(slot.as_bytes().to_vec());
        expect_words(command.as_str(), expected.as_slice()).unwrap_or_else(|error| {
            panic!("the cancel command of the slot {slot:?}: {error}\n{clause}");
        });
    }
}

/// What:
///  A locked namespace that is no service unit of this account's own user manager
///  and holds no task the act may end is named without a stop command,
///  with the reason and the act a person can take instead.
/// Why:
///  This is the one locked state the removal still refuses,
///  and the reason changed with the round that gave every other locked namespace's tasks to the signal stage:
///  the sentence may not say the removal refuses a locked holder for being no unit of the manager,
///  because such a holder is now ended rather than refused.
#[test]
fn a_locked_holder_that_is_not_the_account_s_unit_is_named_without_a_stop_command() {
    let holder: TheHolder<'_> = TheHolder {
        noun: "process",
        named: "4321 (bwrap)",
    };
    let text: String = a_locked_holder(
        A_SLOT,
        &holder,
        "mnt:[4026532360]",
        control_home("user", "work/one"),
        77,
        &WhyNotStopped::NoTaskTheActMayEnd,
    );
    assert!(text.contains("because one of the holders has a user namespace of its own."));
    assert!(text.contains(
        format!(
            "holder process '4321 (bwrap)' in mount namespace mnt:[4026532360] keeps a copy at '{}' (mount 77)",
            control_home("user", "work/one")
        )
        .as_str()
    ));
    assert!(text.contains("the kernel locked every mount it received"));
    assert!(text.contains(
        "it is no service unit of this account's own user manager, and the endability read proved no task of it that this act may end"
    ));
    assert!(
        text.contains("end the sandbox or the container that holds the copy"),
        "the person is told the one act that frees the copy, and it reads {text}"
    );
    assert!(
        !text.contains("systemctl"),
        "a holder the removal may not stop gets no stop command, and it reads {text}"
    );
}

#[test]
fn a_locked_unit_whose_stop_failed_gets_its_own_command_and_state() {
    let holder: TheHolder<'_> = TheHolder {
        noun: "unit",
        named: "watcher.service",
    };
    let text: String = a_locked_holder(
        A_SLOT,
        &holder,
        "mnt:[3]",
        control_home("user", "work/one"),
        9,
        &WhyNotStopped::TheStopFailed {
            said: "the cgroup was still there when T_stop ended",
        },
    );
    assert!(text.contains("the manager's stop failed, or left its cgroup, or the unit restarted: the cgroup was still there when T_stop ended"));
    assert!(
        text.contains("`systemctl --user stop 'watcher.service'`"),
        "the exact command is named with the unit as one shell word, and it reads {text}"
    );
    assert!(text.ends_with('\n'));
}

/// Every cause names what the read found,
/// says nothing was changed,
/// and names the one command that gives the removal a unit of its own.
#[test]
fn every_cause_names_what_the_read_found() {
    let causes: &[(NoUnitNamesThisCommand, &str)] = &[
        (
            NoUnitNamesThisCommand::TheLineCouldNotBeRead {
                said: String::from("No such file or directory (os error 2)"),
            },
            "`/proc/self/cgroup` could not be read (No such file or directory (os error 2))",
        ),
        (
            NoUnitNamesThisCommand::NoUnifiedLine,
            "held no line of the form `0::<path>`",
        ),
        (
            NoUnitNamesThisCommand::NoComponent {
                line: String::from("0::"),
            },
            "its unified line `0::` names no component at all",
        ),
        (
            NoUnitNamesThisCommand::LastComponentIsNoUnit {
                component: String::from("claude-code-bash"),
            },
            "the last component of its unified line, `claude-code-bash`, is no `.service` or `.scope` unit",
        ),
        (
            NoUnitNamesThisCommand::TheTasksCouldNotBeRead {
                unit: String::from("watcher.service"),
                said: String::from("No such file or directory (os error 2)"),
            },
            "the tasks of the unit `watcher.service` could not be read from that unit's own control group (No such file or directory (os error 2))",
        ),
        (
            NoUnitNamesThisCommand::TheTasksAreNotTheKernels {
                unit: String::from("watcher.service"),
            },
            "the file the kernel lists the tasks of `watcher.service` in held something that is no list of process numbers",
        ),
    ];
    for (cause, found) in causes {
        let sentence: String =
            the_refusal_text(A_SLOT, cause, WhatTheRemovalHasChanged::NothingYet);
        assert!(sentence.contains(found), "{cause:?}: {sentence}");
        assert!(
            sentence.contains("Nothing was changed and nothing was ended"),
            "{cause:?}: {sentence}"
        );
        assert!(
            sentence.contains("`systemd-run --user --scope`"),
            "{cause:?}: {sentence}"
        );
        // The slot is a shell word: one name holding a quote shows it closed and reopened.
        let quoted_slot: String = the_refusal_text(
            control_home("user", "work/it's a slot"),
            cause,
            WhatTheRemovalHasChanged::NothingYet,
        );
        assert!(
            quoted_slot
                .contains(format!("\"{}'s a slot\"", control_home("user", "work/it")).as_str()),
            "{cause:?}: {quoted_slot}"
        );
    }
}

/// A component that holds a line break or an escape cannot start a line of the sentence,
/// and a closing backtick inside it cannot end the wrapping.
#[test]
fn a_component_that_holds_a_line_break_cannot_rewrite_the_sentence() {
    let cause: NoUnitNamesThisCommand = NoUnitNamesThisCommand::LastComponentIsNoUnit {
        component: String::from("a\n0::/forged.service\u{1b}[2K`"),
    };
    let sentence: String = the_refusal_text("one", &cause, WhatTheRemovalHasChanged::NothingYet);
    assert_eq!(sentence.matches('\n').count(), 3, "{sentence}");
    assert!(
        sentence.contains("a\\n0::/forged.service\\u{1b}[2K\\`"),
        "{sentence}"
    );
}

/// What:
///  The clause a refusal made at an entry that met a destruction plan an earlier run left:
///  it says this removal has unmounted nothing at the slot and read no mount there,
///  that the plan an earlier run left stands and that this removal did not rewrite it,
///  and it claims no change it did not make.
/// Why:
///  A resumed removal and the entry past a plan that could not be read both stand over a plan file
///  an earlier run wrote,
///  and the clause every refusal of theirs appends is this one.
///  The second-pass read of `0.6.1-alpha.60` found the sentence saying no plan was written while one
///  stood (its finding M2),
///  and the assertions here hold the two states beside this one unchanged too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(whatTheRemovalHasChanged(slot, { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: true })).toContain('the destruction plan an earlier run left stands, and this removal did not rewrite it');
/// ```
#[test]
fn the_clause_over_a_plan_that_stands_says_that_plan_stands_and_was_not_rewritten() {
    let slot: &str = "-rf";
    let clause: String = what_the_removal_has_changed(
        slot,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    );
    for part in [
        "Nothing was destroyed and nothing was ended",
        "the clone and its snapshots stand as this removal found them",
        "this removal has unmounted nothing at '-rf'",
        "the destruction plan an earlier run left stands, and this removal did not rewrite it",
    ] {
        assert!(clause.contains(part), "the clause says {part}: {clause}");
    }
    for absent in [
        "no destruction plan was written",
        "Nothing was changed",
        "had already unmounted",
    ] {
        assert!(
            !clause.contains(absent),
            "the clause does not say {absent}: {clause}"
        );
    }
}

/// What:
///  The same clause at the entry that wrote no plan at all,
///  which is the shape a removal refused after the last refusal a read can make is in.
/// Why:
///  A removal two forces deleted a person's lock for and then refused must not say nothing was changed,
///  and the acts it made are named in front of its sentence by the stop that carries them
///  (`a_stops_first_act.rs`).
///  So this shape says no plan was written and claims no other change.
#[test]
fn the_clause_with_no_plan_written_claims_no_other_change() {
    let clause: String = what_the_removal_has_changed(
        A_SLOT,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: false,
        },
    );
    assert!(
        clause.contains("no destruction plan was written"),
        "the clause says no plan was written: {clause}"
    );
    assert!(
        !clause.contains("Nothing was changed"),
        "the clause claims no change it did not make: {clause}"
    );
    assert!(
        clause.starts_with("Nothing was destroyed and nothing was ended: "),
        "the clause names what it did not do: {clause}"
    );
}

/// What:
///  The clause a resumed removal prints over the plan an earlier run left says that this command read no
///  mount of the slot,
///  and never that the worktree stands mounted,
///  which is the second-pass read of `0.6.1-alpha.63`'s finding L2.
/// Why:
///  A plan an earlier run left stands both for a removal that stopped after its own unmount and for a
///  cancellation that mounted the clone again,
///  and a removal that reads the plan returns before any mount table is read
///  (`slot_state_classification.rs`,
///  `PendingRemoval`),
///  so the sentence that sends a person to work in the slot may not say it is mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = whatTheRemovalHasChanged('-rf', { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: true }); expect(clause).not.toContain('stands mounted');
/// ```
#[test]
fn the_clause_of_a_clone_a_plan_stands_over_claims_no_mount_it_never_read() {
    let clause: String = what_the_removal_has_changed(
        "-rf",
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    );
    assert!(
        !clause.contains("stands mounted"),
        "the clause claims no mount this removal never read: {clause}"
    );
    assert!(
        clause.contains("this removal has unmounted nothing at '-rf'"),
        "the clause says what this removal did not do, at the slot it quotes: {clause}"
    );
    assert!(
        clause.contains("read no mount there"),
        "the clause names the mount it left unread: {clause}"
    );
}

/// What:
///  The same clause,
///  in the state where two forces deleted a person's lock and the line naming it stands above the clause,
///  claims no Git registration it left as it was.
/// Why:
///  Two forces delete the `locked` file under the registration's directory
///  (`removal_forced_acts.rs`,
///  `delete_the_persons_lock`),
///  and the line naming that file is printed above this clause,
///  so the clause said less than the message did:
///  the clause said the clone,
///  its snapshots and the Git registration were as they were,
///  in a message that named the deleted lock
///  (the second-pass read of `0.6.1-alpha.63`'s finding L3).
///  What the clause may claim is what it can check:
///  the clone and its snapshots,
///  and the acts a line above it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = whatTheRemovalHasChanged('-rf', { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: true }); expect(clause).not.toContain('the Git registration are as they were');
/// ```
#[test]
fn the_clause_beside_a_deleted_lock_claims_no_registration_it_left_alone() {
    let clause: String = what_the_removal_has_changed(
        "-rf",
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    );
    assert!(
        !clause.contains("the Git registration are as they were"),
        "the clause claims no registration this command changed: {clause}"
    );
    assert!(
        clause.contains(
            "the lines of the acts of force this message carries name what this removal changed"
        ),
        "the clause points at the lines the message carries for what force did: {clause}"
    );
}
