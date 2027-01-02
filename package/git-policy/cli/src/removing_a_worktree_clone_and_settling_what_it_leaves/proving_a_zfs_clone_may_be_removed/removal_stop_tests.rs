//! What:
//!  The controls of the stops a removal prints:
//!  each names its object,
//!  says nothing was destroyed,
//!  and says what changes before a retry.
//! Why:
//!  The design requires a refusal to name the mismatched dataset,
//!  snapshot or dependency,
//!  keep the registration and the record,
//!  and report the need for administrator lineage recovery before a retry
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//! "Removal and recovery",
//! step 2).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(stop.message()).toMatch(/Nothing was destroyed/);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::MAXIMUM_REFUSED_LINKS_LISTED;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    expect_words,
    the_words,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::{
    PlanRefusal,
    PlanRefusalCause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::guid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    BookmarkRefusalReason,
    RefusedBookmark,
    RemovalStop,
    WhatBecameOfTheClone,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::removal_history::RemovalHistory;
use std::path::PathBuf;

/// Every stop this module can print,
/// each with the sentence it must hold.
fn stops() -> Vec<RemovalStop> {
    return vec![
        RemovalStop::NoBinding {
            slot: String::from("fix-flaky-test"),
            reason: String::from("no such file"),
        },
        RemovalStop::TheSlotIsClaimed {
            slot: String::from("fix-flaky-test"),
            pid: 48213,
            path: PathBuf::from(
                "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/fix-flaky-test.claim.1",
            ),
            forced_act_since: None,
            waited: None,
        },
        RemovalStop::TheClaimCannotBeTaken {
            slot: String::from("fix-flaky-test"),
            said: String::from("the claim file is not one this command wrote"),
        },
        RemovalStop::BindingIncomplete {
            slot: String::from("fix-flaky-test"),
            field: "cloneGuid",
        },
        RemovalStop::DoesNotAnswer {
            object: String::from("tank/wt/fix-flaky-test"),
            reason: String::from("no such dataset"),
        },
        RemovalStop::IdentityDiffers {
            object: String::from("tank/wt/fix-flaky-test"),
            field: "cloneGuid",
            recorded: String::from("1"),
            live: String::from("2"),
        },
        RemovalStop::OriginIsNotTheRecordedOne {
            clone: String::from("tank/wt/fix-flaky-test"),
            recorded: String::from("tank/mono-checkout@origin"),
            live: None,
        },
        RemovalStop::TransferredHistory {
            clone: String::from("tank/wt/fix-flaky-test"),
            snapshot: String::from("tank/wt/fix-flaky-test@earliest"),
            createtxg: 13,
            clone_createtxg: 17,
        },
        RemovalStop::OriginSideHit {
            kind: EntryKind::Bookmark,
            name: String::from("tank/wt/fix-flaky-test#from-earliest"),
            guid: guid(11),
        },
        RemovalStop::OriginInventoryUnreadable {
            slot: String::from("fix-flaky-test"),
            reason: String::from("no such file"),
        },
        RemovalStop::OriginInventoryOfAnotherDataset {
            inventory_dataset: String::from("tank/a"),
            recorded_dataset: String::from("tank/b"),
        },
        RemovalStop::InventoryUnreadable {
            clone: String::from("tank/wt/fix-flaky-test"),
            reason: String::from("input/output error"),
        },
        RemovalStop::BookmarksRefused {
            clone: String::from("tank/wt/fix-flaky-test"),
            refused: vec![RefusedBookmark {
                name: String::from("tank/wt/fix-flaky-test#one"),
                guid: guid(1),
                createtxg: 19,
                reason: BookmarkRefusalReason::Unexplained,
            }],
        },
        RemovalStop::APlanStands {
            slot: String::from("fix-flaky-test"),
            path: PathBuf::from("/repo/.git/plans/1"),
        },
        RemovalStop::PlanUnreadable {
            slot: String::from("one"),
            path: PathBuf::from("/repo/.git/plans/1"),
            refusal: PlanRefusal::at(PlanRefusalCause::NotCanonical, "cloneGuid", "007"),
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::BeRead,
            what_this_run_did_to_the_clone:
                WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
        },
        RemovalStop::UnmountFailed {
            step: String::from("answer-outcome"),
            said: String::from("the handler answered `refused` with errno 16"),
        },
        RemovalStop::TheForcedActEndedTheHoldersFirst {
            slot: String::from("fix-flaky-test"),
            holders: vec![String::from(
                "namespace mnt:[4026532001] holds it at /srv/holder",
            )],
            incomplete: 0,
        },
        RemovalStop::NoRunNonce {
            reason: String::from("the random source failed"),
        },
        RemovalStop::NoOwnerIdentity {
            reason: String::from("no process table"),
        },
        RemovalStop::OriginCheckRefused {
            refusal: Box::new({
                let verdict = crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_verdict::check_planned_origin(
                    &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::marked(),
                    &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::planned(),
                );
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::refusal(verdict)
            }),
            history: RemovalHistory::NothingDestroyed,
        },
    ];
}

/// What:
///  The words one slot makes in a command a person pastes,
///  read as a shell reads them.
/// Why:
///  A slot may hold a space,
///  a `$`,
///  a `;`,
///  a quote or a line break,
///  and it may begin with a dash,
///  so a command that prints it bare is read as several words,
///  as shell syntax,
///  or as an option.
///  The expected list is built from the slot the stop was given,
///  never from the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = [...['git', 'monochromatic-git-policy-cli', 'cancel-worktree-removal', '--'].map(Buffer.from), Buffer.from(slot)];
/// ```
fn the_cancel_words_of_a_slot(slot: &str) -> Vec<Vec<u8>> {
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
    return expected;
}

/// What:
///  Both holder stops print the cancel command so that pasting it hands the wrapper the mark and
///  then the slot as one word,
///  whatever the slot is called.
/// Why:
///  These two sentences are the ones a person reads when a fresh scan still sees the clone held,
///  and the command they name is the way back.
///  Quoting settles which words reach the program,
///  and the mark settles what it does with a word that begins with a dash
///  (`checking_the_source_tree_against_the_rules/every_printed_command_ends_its_options_first_tests.rs`,
///  and the second-pass read of `0.6.1-alpha.60` of 2026-12-02,
///  finding L2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const slot of ['-rf', 'a slot; id']) for (const stop of [holdersSeeTheClone(slot), forcedActEndedTheHoldersFirst(slot)]) expect(wordsOf(cancelCommandOf(stop.message()))).toEqual(theCancelWordsOfASlot(slot));
/// ```
#[test]
fn each_holder_stop_prints_the_cancel_command_with_its_mark_and_its_slot_as_one_word() {
    for slot in ["-rf", "a slot; id", "it's"] {
        for stop in [
            RemovalStop::HoldersSeeTheClone {
                slot: String::from(slot),
                holders: vec![String::from(
                    "namespace mnt:[4026532001] holds it at /srv/holder",
                )],
                incomplete: 0,
            },
            RemovalStop::TheForcedActEndedTheHoldersFirst {
                slot: String::from(slot),
                holders: vec![String::from(
                    "namespace mnt:[4026532001] holds it at /srv/holder",
                )],
                incomplete: 0,
            },
        ] {
            // What: the one command of that sentence a person pastes, from its first word to the backtick that closes it.
            // Why:  the sentence names a second command, and this reads the bytes of the one the finding is about.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const command = cancelCommandOf(stop.message());
            // ```
            let said: String = stop.message();
            let command: String = command_of(
                said.as_str(),
                "git monochromatic-git-policy-cli cancel-worktree-removal",
            );
            expect_words(
                command.as_str(),
                the_cancel_words_of_a_slot(slot).as_slice(),
            )
            .unwrap_or_else(|error| {
                panic!("the cancel command of the slot {slot:?}: {error}\n{said}");
            });
        }
    }
}

/// The two stops a scan's holders take print the count of every refused link,
/// every refused thread link among them,
/// and not the number of lines its result names them with.
#[test]
fn a_holder_stop_prints_every_refused_link() {
    let counted: usize = MAXIMUM_REFUSED_LINKS_LISTED + 63;
    let holders: Vec<String> = vec![String::from("namespace mnt:[9] holds it at /srv/holder")];
    for stop in [
        RemovalStop::HoldersSeeTheClone {
            slot: String::from("fix-flaky-test"),
            holders: holders.clone(),
            incomplete: counted,
        },
        RemovalStop::TheForcedActEndedTheHoldersFirst {
            slot: String::from("fix-flaky-test"),
            holders: holders.clone(),
            incomplete: counted,
        },
    ] {
        let message: String = stop.message();
        assert!(
            message.contains(format!("{counted} further read(s) could not be completed").as_str()),
            "the count is the scan's, and this sentence says {message}"
        );
    }
}

#[test]
fn every_stop_says_what_refused_and_that_nothing_was_destroyed() {
    for stop in stops() {
        let message: String = stop.message();
        assert!(!message.is_empty());
        assert!(
            message.contains("Nothing was destroyed") || message.contains("not destroyed"),
            "the stop says nothing was destroyed: {message}"
        );
        assert!(
            message.contains("Ways forward:"),
            "the stop names the way forward: {message}"
        );
    }
}

/// What:
///  A second command that meets a forced removal's detached child is told that a forced act is in
///  flight and since when,
///  which is not the sentence about another command's own removal.
/// Why:
///  The two waits are different:
///  the command that forked the child has gone,
///  so a person sent to wait for a command would find none,
///  and the moment is the only thing that says how long the act has been running
///  (the alpha.58 read's finding 4).
#[test]
fn a_claim_a_forced_acts_child_holds_is_refused_with_the_act_and_its_moment() {
    let moment: &str = "2026-11-30T05:41:07-05:00";
    let in_flight: String = RemovalStop::TheSlotIsClaimed {
        slot: String::from("fix-flaky-test"),
        pid: 48213,
        path: PathBuf::from(
            "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/fix-flaky-test.claim.1",
        ),
        forced_act_since: Some(String::from(moment)),
        waited: None,
    }
    .message();
    assert!(
        in_flight.contains("another removal of the worktree")
            && in_flight.contains("is still running"),
        "the sentence names the removal still running: {in_flight}"
    );
    assert!(
        in_flight.contains(moment),
        "the sentence names the moment it began: {in_flight}"
    );
    assert!(
        in_flight.contains("receipt"),
        "the sentence says where how it came out is filed: {in_flight}"
    );
    // The sentence of a command's own claim says nothing about a forced act.
    let commands: String = RemovalStop::TheSlotIsClaimed {
        slot: String::from("fix-flaky-test"),
        pid: 48213,
        path: PathBuf::from(
            "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/fix-flaky-test.claim.1",
        ),
        forced_act_since: None,
        waited: None,
    }
    .message();
    assert!(
        !commands.contains("forced act"),
        "another command's own claim is not a forced act: {commands}"
    );
    assert!(
        commands.contains("another command holds the lock on the worktree"),
        "and it is said as that: {commands}"
    );
}

///  The stop that sees a holder after the act ran says the act was asked once,
///  names both states the scan cannot tell apart,
///  and sends the person to a removal that carries two forces.
/// Why:
///  The sentence said the scan saw the clone "after the forced act ended the holders the scan
///  before it saw",
///  which is false when the act ended nothing,
///  and its way forward named no force count,
///  so a person running it as they had would end no holder
///  (the alpha.58 read's Finding 10).
#[test]
fn the_stop_that_sees_a_holder_again_says_what_the_act_was_asked_and_what_ends_it() {
    let stop: RemovalStop = RemovalStop::TheForcedActEndedTheHoldersFirst {
        slot: String::from("fix-flaky-test"),
        holders: vec![String::from(
            "namespace mnt:[4026532001] holds it at /srv/holder",
        )],
        incomplete: 0,
    };
    let said: String = stop.message();
    for expected in [
        "asked the forced act once, before this scan ran",
        "does not say whether the act ended a task there and another took the copy afterwards",
        "run `git worktree remove --force --force` again",
        "holds the clone through its working directory or an open file",
    ] {
        assert!(
            said.contains(expected),
            "the sentence says {expected:?}: {said}"
        );
    }
    assert!(
        !said.contains("after the forced act ended the holders the scan before it saw"),
        "the sentence claims the act ended the holders: {said}"
    );
}

/// What:
///  The unmount's stop says that no force count reaches a holder of the command's own namespace,
///  and that the forced act runs after the unmount,
///  not before it.
/// Why:
///  The sentence said two forces hand the holders to the forced arm,
///  which is what a person who typed two forces and met a shell standing in the slot read,
///  and the arm was never asked:
///  the unmount comes before it
///  (the alpha.58 read's Finding 16).
#[test]
fn the_unmounts_stop_says_no_force_count_ends_the_holder_that_stopped_it() {
    let stop: RemovalStop = RemovalStop::UnmountFailed {
        step: String::from("answer-outcome"),
        said: String::from("the handler answered `refused` with errno 16"),
    };
    let said: String = stop.message();
    for expected in [
        "before the forced act is asked",
        "working folder or open file is inside the worktree",
        "no force count ends the one that stopped this unmount",
        "that act runs only after this step has proved the worktree unmounted",
    ] {
        assert!(
            said.contains(expected),
            "the sentence says {expected:?}: {said}"
        );
    }
    assert!(
        !said
            .to_lowercase()
            .contains("two forces hand the holders to the forced arm"),
        "the sentence promises the holder that stopped it to the act: {said}"
    );
}

/// What:
///  A `slot-identity` refusal names both ways that work:
///  run the removal again,
///  or `cancel-worktree-removal` to put the clone back.
/// Why:
///  An old root handler answers `slot-identity` when the slot record is gone after a reboot,
///  and a sentence that named only an unidentified holder left no way forward.
#[test]
fn the_slot_identity_stop_names_running_the_removal_again_and_the_cancel_command() {
    let stop: RemovalStop = RemovalStop::UnmountFailed {
        step: String::from("slot-identity"),
        said: String::from("no slot identity record stands for `one`"),
    };
    let said: String = stop.message();
    assert!(
        said.contains("did not prove the clone absent"),
        "the stop names the step that refused: {said}"
    );
    assert!(
        said.contains("run the removal again"),
        "the stop names typing the removal again: {said}"
    );
    assert!(
        said.contains("cancel-worktree-removal"),
        "the stop names the command that puts the clone back: {said}"
    );
    assert!(
        !said.contains("find what holds the clone"),
        "the stop does not send the person to look for a holder instead: {said}"
    );
}

/// What:
///  A missing receipt leaves the outcome of an unmount open.
/// Why:
///  ZED can deliver the request after the command has stopped waiting.
///  An unconfirmed receipt tells us nothing about a process holding the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = unmountFailed('receipt', observation).message();
/// ```
#[test]
fn a_missing_receipt_does_not_identify_a_holder_or_authorize_a_force() {
    let observation = "the receipt did not answer this request";
    let stop = RemovalStop::UnmountFailed {
        step: String::from("receipt"),
        said: String::from(observation),
    };
    let message = stop.message();
    assert!(message.contains(observation), "{message}");
    assert!(message.contains("a late unmount"), "{message}");
    assert!(
        message.contains("cancel-worktree-removal <slot>"),
        "{message}"
    );
    assert!(!message.contains("find what holds the clone"), "{message}");
    assert!(!message.contains("run the removal again"), "{message}");
}

/// What:
///  A refusal of the staging folder describes its requirements without claiming a holder blocked the unmount.
/// Why:
///  A real refusal left an empty folder with a group bit from its cache and the clone at its slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(message("staging-folder")).toContain("0700");
/// ```
#[test]
fn a_staging_folder_refusal_explains_the_checks_without_claiming_a_holder() {
    let stop = RemovalStop::UnmountFailed {
        step: String::from("staging-folder"),
        said: String::from("the handler cancelled this request"),
    };
    let text = stop.message();
    for part in [
        "staging-folder",
        "empty",
        "0700",
        "cache",
        "owner",
        "cancelled",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
    assert!(!text.contains("find what holds the clone"), "{text}");
}

/// What:
///  The words a shell gives the program for one printed command,
///  read from the part of it before the value the sentence asks a person to fill in.
/// Why:
///  `settle-worktree-clone-record` ends its command with a `<...>` word a person replaces,
///  and the parser refuses the angle brackets a shell reads as redirections,
///  so the part read here is the part that carries the slot,
///  which is the part this control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOfThePrintedCommand = (command) => theWords(command.split(' --confirm-clone-guid')[0]);
/// ```
fn the_words_of_the_printed_command(command: &str) -> Vec<Vec<u8>> {
    let before_the_asked_value: &str = match command.split_once(" --confirm-clone-guid") {
        Some((before, _asked)) => before,
        None => command,
    };
    return the_words(before_the_asked_value).unwrap_or_else(|error| {
        panic!("the command {command:?} is not a command a shell reads back: {error}");
    });
}

/// What:
///  The words the settling command is given for one slot:
///  its program's two words,
///  its own word,
///  the slot twice,
///  and the option between them.
/// Why:
///  The command ends every sentence that offers it with the same two spellings of the slot,
///  so one builder answers all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSettlingWords = (slot) => ['git', 'monochromatic-git-policy-cli', 'settle-worktree-clone-record', slot, '--confirm-removal-of', slot].map(Buffer.from);
/// ```
fn the_settling_words(slot: &str) -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in [
        "git",
        "monochromatic-git-policy-cli",
        "settle-worktree-clone-record",
    ] {
        words.push(word.as_bytes().to_vec());
    }
    words.push(slot.as_bytes().to_vec());
    words.push("--confirm-removal-of".as_bytes().to_vec());
    words.push(slot.as_bytes().to_vec());
    return words;
}

/// What:
///  The words a `git worktree` command is given for one slot:
///  the program's two words,
///  the subcommand's own words,
///  the mark that ends its options,
///  and the slot.
/// Why:
///  A slot may begin with a dash,
///  and without the mark the program reads it as one more option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWorktreeWords = (ownWords, slot) => ['git', 'worktree', ...ownWords, '--', slot].map(Buffer.from);
/// ```
fn the_worktree_words(
    own_words: &[&str],
    slot: &str,
) -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in ["git", "worktree"] {
        words.push(word.as_bytes().to_vec());
    }
    for word in own_words {
        words.push(word.as_bytes().to_vec());
    }
    words.push(b"--".to_vec());
    words.push(slot.as_bytes().to_vec());
    return words;
}

/// What:
///  Every stop of the two files of sentences that prints a slot inside a command,
///  with each command's opening words and the words a shell must read back from it.
/// Why:
///  The two files are the whole set,
///  so a stop a later sentence adds to either of them without quoting its slot,
///  is a stop this control still misses;
///  the list below says so by naming each stop and each command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theStopsThatPrintASlot = (slot) => [ [planUnreadable(slot), [['git monochromatic-git-policy-cli settle-worktree-clone-record', theSettlingWords(slot)], ['git worktree remove --force', theWorktreeWords(['remove', '--force'], slot)]]], ... ];
/// ```
fn the_stops_that_print_a_slot(
    slot: &str
) -> Vec<(RemovalStop, Vec<(&'static str, Vec<Vec<u8>>)>)> {
    let settling: &'static str = "git monochromatic-git-policy-cli settle-worktree-clone-record";
    let cancelled: &'static str = "git monochromatic-git-policy-cli cancel-worktree-removal";
    let removing: &'static str = "git worktree remove --force";
    let removing_twice: &'static str = "git worktree remove --force --force";
    let unlocking: &'static str = "git worktree unlock";
    return vec![
        (
            RemovalStop::PlanUnreadable {
                slot: String::from(slot),
                path: PathBuf::from("/repo/.git/plans/1"),
                refusal: PlanRefusal::at(PlanRefusalCause::NotCanonical, "cloneGuid", "007"),
                what_the_plan_could_not_do: WhatThePlanCouldNotDo::BeRead,
                what_this_run_did_to_the_clone:
                    WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
            },
            vec![
                (settling, the_settling_words(slot)),
                (removing, the_worktree_words(&["remove", "--force"], slot)),
            ],
        ),
        (
            RemovalStop::TheCloneCannotBeProved {
                slot: String::from(slot),
                cause: String::from("the record's GUID is not the pool's"),
                recorded_guid: String::from("007"),
                answered_guid: Some(String::from("008")),
            },
            vec![(
                removing_twice,
                the_worktree_words(&["remove", "--force", "--force"], slot),
            )],
        ),
        (
            RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone {
                slot: String::from(slot),
                path: PathBuf::from("/repo/.git/plans/1"),
                reason: String::from("no such dataset"),
            },
            // The settling command refuses an unreadable plan, so no command of its is printed.
            vec![],
        ),
        (
            RemovalStop::TheLocksWordsAreNotThisAdds {
                slot: String::from(slot),
                cause: String::from("the lock file names another add's process"),
            },
            vec![
                (unlocking, the_worktree_words(&["unlock"], slot)),
                (
                    removing_twice,
                    the_worktree_words(&["remove", "--force", "--force"], slot),
                ),
            ],
        ),
        (
            RemovalStop::ThePlanCouldNotHoldTheAnswer {
                slot: Some(String::from(slot)),
                path: PathBuf::from("/repo/.git/plans/1"),
                said: String::from("the filesystem refused the write"),
                what_became_of_the_clone: WhatBecameOfTheClone::Standing,
            },
            vec![(cancelled, the_cancel_words_of_a_slot(slot))],
        ),
        (
            RemovalStop::TheCloneIsUnmountedBeforeThisStop {
                slot: String::from(slot),
                then: Box::new(RemovalStop::DoesNotAnswer {
                    object: String::from("tank/wt/fix-flaky-test"),
                    reason: String::from("no such dataset"),
                }),
            },
            vec![(cancelled, the_cancel_words_of_a_slot(slot))],
        ),
        (
            RemovalStop::TheCloneIsTheSettlingCommands {
                slot: String::from(slot),
                path: PathBuf::from("/repo/.git/plans/1"),
                head: String::from("present"),
            },
            vec![(settling, the_settling_words(slot))],
        ),
        (
            RemovalStop::TheClonesAbsenceCouldNotBeProved {
                slot: String::from(slot),
                path: PathBuf::from("/repo/.git/plans/1"),
                head: String::from("present"),
                reason: String::from("the pool listed no name"),
            },
            vec![(settling, the_settling_words(slot))],
        ),
    ];
}

/// What:
///  Every stop that prints a slot inside a command quotes it as one word,
///  which is the name a shell reads back,
///  and puts the end-of-options mark before it wherever the program takes one.
/// Why:
///  A slot a person typed may hold a space,
///  a quote or a `;`,
///  and one that begins with a dash reaches a program as an option,
///  so a command copied from the sentence is refused or names another path
///  (the second-pass read of `0.6.1-alpha.65`,
///  finding L2).
///  The two slots are the two shapes the quoting and the mark answer,
///  and the settling command refuses the mark,
///  so its slot is quoted and carries no `--`.
#[test]
fn every_stop_that_prints_a_slot_prints_it_as_one_word_after_the_end_of_options() {
    for slot in ["a slot; id", "-rf"] {
        for (stop, commands) in the_stops_that_print_a_slot(slot) {
            let said: String = stop.message();
            for (opening, expected) in commands {
                let command: String = command_of(said.as_str(), opening);
                let words: Vec<Vec<u8>> = the_words_of_the_printed_command(command.as_str());
                assert_eq!(
                    words, expected,
                    "the command {command:?} of the slot {slot:?}, in the sentence {said}"
                );
            }
        }
    }
}

/// What:
///  Every state a refused plan write can stand in says where the clone is and the way back that state allows.
/// Why:
///  The write stands at three points of the removal:
///  before the destroy is asked,
///  between a batch's answers,
///  and after the head's proof.
///  One sentence said "the clone stands" at all of them,
///  which is false where the pool proved the clone gone and unproved where the destroy's effect was not read,
///  and no state named the way back
///  (finding L1 of the second-pass read of `0.6.1-alpha.67`,
///  of 2026-12-07).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [state, clause] of [['destroyed', 'proved the clone destroyed'], ['unproved', 'has not proved whether it took it'], ['standing', 'still stands on the pool']]) expect(theStop(state).message()).toContain(clause);
/// ```
#[test]
fn every_state_of_a_refused_plan_write_says_where_the_clone_is_and_the_way_back() {
    let slot: &str = "fix-flaky-test";
    let states: [(WhatBecameOfTheClone, &str); 3] = [
        (
            WhatBecameOfTheClone::Destroyed,
            "The pool has proved the clone destroyed",
        ),
        (
            WhatBecameOfTheClone::Unproved,
            "the pool has not proved whether it took it",
        ),
        (
            WhatBecameOfTheClone::Standing,
            "The clone still stands on the pool",
        ),
    ];
    for (state, clause) in states {
        let said: String = RemovalStop::ThePlanCouldNotHoldTheAnswer {
            slot: Some(String::from(slot)),
            path: PathBuf::from("/repo/.git/plans/1"),
            said: String::from("the filesystem refused the write"),
            what_became_of_the_clone: state,
        }
        .message();
        for expected in [
            "unmounted the clone from its slot",
            "the slot's own folder holds no clone any more",
            "Ways forward:",
            "`git monochromatic-git-policy-cli cancel-worktree-removal -- fix-flaky-test`",
        ] {
            assert!(
                said.contains(expected),
                "the sentence of the {state:?} state says {expected:?}: {said}"
            );
        }
        assert!(
            said.contains(clause),
            "the sentence of the {state:?} state names what became of the clone: {said}"
        );
    }
    let destroyed: String = RemovalStop::ThePlanCouldNotHoldTheAnswer {
        slot: Some(String::from(slot)),
        path: PathBuf::from("/repo/.git/plans/1"),
        said: String::from("the filesystem refused the write"),
        what_became_of_the_clone: WhatBecameOfTheClone::Destroyed,
    }
    .message();
    assert!(
        !destroyed.contains("the clone stands"),
        "a clone the pool proved gone never stands in the sentence: {destroyed}"
    );
}

/// What:
///  A stop the removal takes after its unmount says the clone left its slot and names the way back.
/// Why:
///  The five stops that carry the clause are raised both before and after the unmount,
///  so their own sentences say what refused and nothing of the slot,
///  and a person who reads only those looks for work in an underlay the next mount covers
///  (finding L3 of the second-pass read of `0.6.1-alpha.67`,
///  of 2026-12-07).
///  The clause is added where the removal knows the clone left its slot,
///  and a stop raised before the unmount keeps the words it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aDoesNotAnswer.afterTheUnmount('fix-flaky-test').message()).toContain('unmounted the clone from its slot `fix-flaky-test`');
/// expect(aDoesNotAnswer.message()).not.toContain('unmounted the clone from its slot');
/// ```
#[test]
fn a_stop_after_the_unmount_says_the_clone_left_its_slot_and_the_way_back() {
    let slot: &str = "a slot; id";
    let before: RemovalStop = RemovalStop::DoesNotAnswer {
        object: String::from("tank/wt/a slot; id"),
        reason: String::from("no such dataset"),
    };
    let said_before: String = before.message();
    assert!(
        !said_before.contains("unmounted the clone from its slot"),
        "a stop raised before the unmount says nothing about a slot it has not left: {said_before}"
    );
    let after: RemovalStop = before.after_the_unmount(slot);
    assert!(
        matches!(
            &after,
            RemovalStop::TheCloneIsUnmountedBeforeThisStop { .. }
        ),
        "the stop is carried inside the clause that says the clone left its slot: {after:?}"
    );
    let said_after: String = after.message();
    assert!(
        said_after.contains("unmounted the clone from its slot `a slot; id`"),
        "the sentence names the slot the clone left: {said_after}"
    );
    let command: String = command_of(
        said_after.as_str(),
        "git monochromatic-git-policy-cli cancel-worktree-removal",
    );
    expect_words(
        command.as_str(),
        the_cancel_words_of_a_slot(slot).as_slice(),
    )
    .unwrap_or_else(|error| {
        panic!("the cancel command of the slot {slot:?}: {error}\n{said_after}");
    });
    // What: the clause added twice is added once.
    // Why:  two callers wrap one stop where the completion follows the entry, and a sentence that repeated the
    //  clause would read as two unmounts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(after.afterTheUnmount(slot).message()).toBe(after.message());
    // ```
    let twice: String = after.clone().after_the_unmount(slot).message();
    assert_eq!(
        twice, said_after,
        "the clause stands once however often it is added"
    );
}

/// What:
///  A holder refusal explains how to free the mount without guessing a force count.
/// Why:
///  Even a caller that supplied two forces can receive this step.
#[test]
fn the_stop_a_handler_s_holder_word_names_says_what_ends_the_holder() {
    let stop: RemovalStop = RemovalStop::UnmountFailed {
        step: String::from(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord::HolderHeld.word(),
        ),
        said: String::from("the handler answered `cancelled` with errno 0"),
    };
    let said: String = stop.message();
    for expected in [
        "another mount of the worktree",
        "the worktree stays where it is",
        "the handler answered `cancelled` with errno 0",
        "run the removal again",
        "two forces",
    ] {
        assert!(
            said.contains(expected),
            "the sentence says {expected:?}: {said}"
        );
    }
    for unwanted in [
        "fewer than two forces were given",
        "`doctor` prints the holders it finds",
        "no force count reaches the holder that stopped this unmount",
        "could not",
    ] {
        assert!(
            !said.contains(unwanted),
            "the sentence claims {unwanted:?}: {said}"
        );
    }
}

/// What:
///  A permission refusal points to the caller's delegation and keeps the retry on its existing plan.
/// Why:
///  An encrypted checkout with only the add grants returned EPERM with no holder.
///  Repeating the same removal after granting descendant destroy resumed that plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const code of [EPERM, EACCES]) expect(theStop(code)).toContain('doctor');
/// ```
#[test]
fn a_permission_refusal_of_the_clone_destroy_names_the_delegation_check() {
    for code in [libc::EPERM, libc::EACCES] {
        let errno: u32 = u32::try_from(code).expect("the permission error is positive");
        let stop: RemovalStop = RemovalStop::TheHeadDestroyWasRefused {
            errno: Some(errno),
            names: vec![String::from("clone@still-there")],
        };
        let said: String = stop.message();
        assert!(said.contains(&format!("errno {errno}")), "{said}");
        for expected in [
            "clone@still-there",
            "git monochromatic-git-policy-cli doctor",
            "delegation",
            "`destroy`",
            "`mount`",
            "descendants",
            "run the removal again",
            "plan",
        ] {
            assert!(said.contains(expected), "{expected}: {said}");
        }
        assert!(!said.contains("release what holds"), "{said}");
    }
}

/// What:
///  A missing error or an unrelated error gives no evidence of a permission refusal.
/// Why:
///  The same diagnostic must keep the remaining names without directing the caller to grant access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const code of [undefined, EIO]) expect(theStop(code)).not.toContain('delegation');
/// ```
#[test]
fn the_clone_destroy_does_not_guess_a_permission_error() {
    let io_error: u32 = u32::try_from(libc::EIO).expect("the I/O error is positive");
    for errno in [None, Some(io_error)] {
        let stop: RemovalStop = RemovalStop::TheHeadDestroyWasRefused {
            errno,
            names: Vec::new(),
        };
        let said: String = stop.message();
        assert!(said.contains("no snapshot of this clone is left"), "{said}");
        assert!(said.contains("run the removal again"), "{said}");
        assert!(!said.contains("delegation"), "{said}");
    }
}

/// The settling command refuses a reused name and a plan nobody can read,
/// so a stop about either never offers it as the way through.
#[test]
fn a_state_the_settling_command_refuses_is_not_sent_to_it() {
    let reused: String = RemovalStop::TheCloneNameWasReused {
        name: String::from("tank/wt/fix-flaky-test"),
        recorded_guid: String::from("007"),
        live_guid: String::from("008"),
    }
    .message();
    assert!(!reused.contains("settle-worktree-clone-record"), "{reused}");
    let gone: String = RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone {
        slot: String::from("fix-flaky-test"),
        path: PathBuf::from("/repo/.git/plans/1"),
        reason: String::from("no such dataset"),
    }
    .message();
    assert!(!gone.contains("settle-worktree-clone-record"), "{gone}");
    // The owner's answer of 2026-11-28 has this refusal name the command, so it names it with its limit.
    let unread: String = RemovalStop::PlanUnreadable {
        slot: String::from("fix-flaky-test"),
        path: PathBuf::from("/repo/.git/plans/1"),
        refusal: PlanRefusal::at(PlanRefusalCause::NotCanonical, "cloneGuid", "007"),
        what_the_plan_could_not_do: WhatThePlanCouldNotDo::BeRead,
        what_this_run_did_to_the_clone:
            WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
    }
    .message();
    assert!(
        unread.contains("settles nothing from a plan it cannot read"),
        "{unread}"
    );
}
