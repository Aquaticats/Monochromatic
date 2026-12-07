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

use crate::clone_holder_scan::holder_scan::MAXIMUM_REFUSED_LINKS_LISTED;
use crate::testing::a_printed_command_and_its_words::{
    command_of,
    expect_words,
};
use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_removal_proof_and_plan::plan_refusal::{
    PlanRefusal,
    PlanRefusalCause,
};
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::guid;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    BookmarkRefusalReason,
    RefusedBookmark,
    RemovalStop,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
use crate::worktree_removal_deferred_origin_check::removal_history::RemovalHistory;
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
                let verdict = crate::worktree_removal_deferred_origin_check::origin_verdict::check_planned_origin(
                    &crate::worktree_removal_deferred_origin_check::fixtures::marked(),
                    &crate::worktree_removal_deferred_origin_check::fixtures::planned(),
                );
                crate::worktree_removal_deferred_origin_check::fixtures::refusal(verdict)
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
///  (`source_guard/every_printed_command_ends_its_options_first_tests.rs`,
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
    }
    .message();
    assert!(
        in_flight.contains("a forced act is in flight"),
        "the sentence names the forced act: {in_flight}"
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
    }
    .message();
    assert!(
        !commands.contains("forced act"),
        "another command's own claim is not a forced act: {commands}"
    );
    assert!(
        commands.contains("another command holds the claim"),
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
        "working directory or open file is inside the clone",
        "no read of this release names one, and no force count ends one",
        "that act runs only after this step has proved the clone unmounted",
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
