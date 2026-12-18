//! What:
//!  The controls of the line a management word prints about a forced act of its own slot:
//!  a failed receipt beside a standing plan,
//!  a settled plan,
//!  a receipt of an act that succeeded,
//!  a file that cannot be read as a receipt,
//!  a receipt of another request,
//!  and the proof that no read writes anything.
//! Why:
//!  The line is read through the slot's own binding record and its plan,
//!  which is the path both words take,
//!  so a control here holds the whole of what a person's `cancel-worktree-removal`
//!  or `settle-worktree-clone-record` prints about an act
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Whether a failure in the detached child is printed by the next command",
//!  way B).
//!  The receipts folder a control writes is the fixture's own,
//!  because the release reads this boot's root-owned folder under `/run`,
//!  where a control may not write;
//!  the read is the reader's,
//!  which takes the folder as a value,
//!  and the words' own call asks for this boot's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theFailedActsLineOfASlot({ commonDir, slot, receipts })).toBeDefined();
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_receipt_of_a_failed_act_a_word_says::{
    TheSlotAWordReads,
    the_failed_acts_line_a_word_says,
    with_the_acts_line,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    RemovalFixture,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_line::{
    TheSlotsReceiptLine,
    the_failed_acts_line_of_a_slot,
};
use std::path::PathBuf;

/// The nonce of a request that is no this plan's.
///
/// Why:
///  The plan's own reader is what a command asks,
///  so the nonce a control's receipt carries is read from the plan itself,
///  and this one is a second request's.
const A_RECEIPT_OF_ANOTHER_REQUEST: &str = "6f1c9d2a7b4e40a1b8c1d3e5f7091a2b";

/// The word the act's child files for a plan it could not reread,
/// which is `removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/forced_removal_words.rs`'s and the
/// step `the_detached_child.rs` files it at.
const THE_BLIND_STEP: &str = "holder-blind";

/// What:
///  A removal fixture with a standing plan and a receipts folder of its own.
/// Why:
///  The line is read from the plan a removal wrote,
///  and from the folder the act files in,
///  and the fixture's own writer is what makes a plan the grammar accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { fixture, receipts } = aSlotWithAStandingPlan('failed-act-word');
/// ```
struct ASlotWithAStandingPlan {
    fixture: RemovalFixture,
    receipts: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces,
}

impl ASlotWithAStandingPlan {
    fn over(name: &str) -> ASlotWithAStandingPlan {
        let fixture: RemovalFixture = RemovalFixture::healthy(name);
        fixture.plant_a_plan(HeadWord::Present, Vec::new());
        let receipts: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces =
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces::home(
                fixture.common(),
            );
        std::fs::create_dir_all(receipts.directory()).expect("the fixture's record home");
        return ASlotWithAStandingPlan {
            fixture,
            receipts,
        };
    }

    /// The question both words ask,
    /// over the record the fixture wrote and the folder the act files in.
    ///
    /// Why:
    ///  The slot is the record's own and not a word a control types,
    ///  so each arm reads the same pair a person's command would,
    ///  and the folder is the fixture's,
    ///  because the release's own read names this boot's.
    fn ask<'a>(
        &'a self,
        slot: &'a str,
    ) -> TheSlotsReceiptLine<'a> {
        return TheSlotsReceiptLine {
            common_dir: self.fixture.common(),
            slot,
        };
    }

    fn plan_path(&self) -> PathBuf {
        return self
            .fixture
            .plan_folder()
            .join(self.fixture.recorded().clone_guid.file_name());
    }
}

/// The slot the fixture's own binding record names.
fn slot_name(fixture: &RemovalFixture) -> String {
    return fixture.recorded().slot;
}

/// One receipt the act's child would file for this fixture's clone.
fn a_receipt(
    fixture: &RemovalFixture,
    outcome: ReceiptOutcome,
    nonce: &str,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: fixture.recorded().clone_guid,
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse(nonce).expect("the control's nonce is canonical"),
        outcome,
        mount: None,
        // What: the step word the grammar allows on this outcome, which is none on an act that finished.
        // Why:  a `done` receipt that named a step is one this build's own reader refuses, so the file would say nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // failedStep: outcome === 'done' ? undefined : THE_BLIND_STEP,
        // ```
        failed_step: match outcome {
            ReceiptOutcome::Done => None,
            _stopped_short => Some(String::from(THE_BLIND_STEP)),
        },
        errno: None,
        boot: String::from("a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"),
        time: String::from("2026-11-29T19:07:09-05:00"),
        said: None,
    };
}

/// The plan's own unmount nonce,
/// read from the plan the fixture published.
fn the_plans_nonce(fixture: &RemovalFixture) -> String {
    let path: PathBuf = fixture
        .plan_folder()
        .join(fixture.recorded().clone_guid.file_name());
    let plan = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan_at(
        path.as_path(),
        path.file_name().and_then(|name| return name.to_str()),
    )
    .expect("the fixture's plan reads back");
    return String::from(plan.facts.unmount_nonce.as_str());
}

/// What:
///  The answer a control files at the place the release reads it.
/// Why:
///  The act files its answer in the account's own record home and in no folder of the handler's,
///  so a control writes the answer's own text where the release looks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(traces.receiptPath(guid), receipt.text());
/// ```
fn file_the_answer(
    slot: &ASlotWithAStandingPlan,
    outcome: ReceiptOutcome,
    nonce: &str,
) {
    let receipt: CloneMountReceipt = a_receipt(&slot.fixture, outcome, nonce);
    std::fs::write(
        slot.receipts
            .receipt_path(slot.fixture.recorded().clone_guid),
        receipt.text(),
    )
    .expect("the answer lands where the release reads it");
}

/// A failed receipt beside a standing plan is the line the word prints,
/// twice in a row.
#[test]
fn a_failed_receipt_beside_a_standing_plan_is_the_line_a_word_prints_twice() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-failed-act-line");
    let nonce: String = the_plans_nonce(&slot.fixture);
    file_the_answer(&slot, ReceiptOutcome::Failed, nonce.as_str());
    let first: Option<String> =
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str()));
    let second: Option<String> =
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str()));
    assert!(first.is_some(), "a failed receipt beside a plan is a line");
    assert_eq!(first, second, "the second command says what the first said");
    let line: String = first.expect("the line the word prints");
    assert!(
        line.contains(CLONE.rsplit('/').next().unwrap_or(CLONE)),
        "the line names the slot the word's own arguments named: {line}"
    );
    assert!(
        line.contains(THE_BLIND_STEP),
        "the line names the step the act stopped at: {line}"
    );
}

/// A settled plan prints nothing.
#[test]
fn a_settled_plan_prints_nothing() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-settled-plan-line");
    let nonce: String = the_plans_nonce(&slot.fixture);
    file_the_answer(&slot, ReceiptOutcome::Failed, nonce.as_str());
    std::fs::remove_file(slot.plan_path().as_path()).expect("the settled plan's file goes");
    assert_eq!(
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str())),
        None,
        "a plan a removal ended is no state, so the word says nothing about an act"
    );
}

/// A receipt of an act that succeeded prints nothing.
#[test]
fn a_receipt_of_an_act_that_succeeded_prints_nothing() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-done-act-line");
    let nonce: String = the_plans_nonce(&slot.fixture);
    file_the_answer(&slot, ReceiptOutcome::Done, nonce.as_str());
    assert_eq!(
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str())),
        None,
        "an act that finished is no news for the next command"
    );
}

/// A file that is no receipt is said to be so,
/// and the word goes on.
#[test]
fn a_file_that_is_not_a_receipt_is_said_to_be_so() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-not-a-receipt-line");
    let entry: PathBuf = slot
        .receipts
        .receipt_path(slot.fixture.recorded().clone_guid);
    std::fs::create_dir_all(slot.receipts.directory()).expect("the fixture's record home");
    std::fs::write(entry.as_path(), "not a receipt at all\n")
        .expect("the control writes the file the read must refuse");
    let line: String = the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str()))
        .expect("a file no reader can read as a receipt is said to be so");
    assert!(
        line.contains("cannot be read as one"),
        "the line says the file is no receipt: {line}"
    );
}

/// A receipt of another request is not printed.
#[test]
fn a_receipt_of_another_request_is_not_printed() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-another-request-line");
    file_the_answer(&slot, ReceiptOutcome::Failed, A_RECEIPT_OF_ANOTHER_REQUEST);
    assert_eq!(
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str())),
        None,
        "a receipt of another request is another run's answer to another plan"
    );
}

/// Reading the line writes nothing:
/// the two folders' listings and every file's bytes are what they were.
#[test]
fn the_read_stores_nothing() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("word-line-stores-nothing");
    let nonce: String = the_plans_nonce(&slot.fixture);
    file_the_answer(&slot, ReceiptOutcome::Refused, nonce.as_str());
    let before: Vec<String> = every_entry_and_byte(&slot);
    let _first: Option<String> =
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str()));
    let _second: Option<String> =
        the_failed_acts_line_of_a_slot(&slot.ask(slot_name(&slot.fixture).as_str()));
    let after: Vec<String> = every_entry_and_byte(&slot);
    assert_eq!(
        before, after,
        "no marker records that the line was printed, and no file is moved or rewritten"
    );
}

/// Every entry of the two folders with every byte of every file.
fn every_entry_and_byte(slot: &ASlotWithAStandingPlan) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for folder in [
        slot.receipts.directory().to_path_buf(),
        slot.fixture.plan_folder(),
    ] {
        let mut names: Vec<PathBuf> = Vec::new();
        for entry in std::fs::read_dir(folder.as_path())
            .expect("the folder the word's read lists is one the control made")
        {
            let listed = entry.expect("the entry the folder lists");
            names.push(listed.path());
        }
        names.sort();
        for path in names {
            kept.push(format!(
                "{} {}",
                path.display(),
                std::fs::read_to_string(path.as_path())
                    .expect("the file the read opened is one the control wrote")
            ));
        }
    }
    return kept;
}

/// The line sits in front of the words the word prints,
/// and a slot with nothing to say prints its own words unchanged.
#[test]
fn the_line_sits_in_front_of_the_words_a_word_prints() {
    assert_eq!(
        with_the_acts_line(Some("the act did not finish"), "cancelled the removal"),
        String::from("the act did not finish\ncancelled the removal"),
        "the act's line is first, and the words follow on their own line"
    );
    assert_eq!(
        with_the_acts_line(None, "cancelled the removal"),
        String::from("cancelled the removal"),
        "a slot with nothing to say prints exactly its own words"
    );
}

/// What:
///  The line a management word prints for a slot whose removal went on in a new
///  program and finished with something left to do,
///  and the silence of the same slot when its report named nothing.
/// Why:
///  Both words ask one function,
///  so a word says what this answers about the slot it names,
///  and both words ask it
///  (`the_record_of_a_handed_on_removal.rs`,
///  round C7 of the unmount build plan).
///  The record is keyed by the slot's name and written where the two words already read a slot's traces,
///  so the control writes it there and asks the words' own question.
#[test]
fn a_word_says_what_a_handed_on_removal_left_and_nothing_after_a_clean_finish() {
    let slot: ASlotWithAStandingPlan = ASlotWithAStandingPlan::over("handed-on-removal-word");
    let clone: DatasetGuid = slot.fixture.recorded().clone_guid;
    let name: String = slot_name(&slot.fixture);
    // What: the record a finished hand-over left,
    // saying its report names work.
    // Why: this is the state the owner's answer describes,
    // and the two words are the ones a person runs on a slot whose removal did not finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheFinishedRecord({ commonDir: fixture.common(), slot: name, cloneGuid: clone, namesWork: true });
    // ```
    crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::write_the_finished_record(
        slot.fixture.common(),
        name.as_str(),
        clone,
        true,
    )
    .expect("the record lands in the fixture's own record home");
    let said: String = the_failed_acts_line_a_word_says(&TheSlotAWordReads {
        common_dir: slot.fixture.common(),
        slot: name.as_str(),
    })
    .expect("a record that names work answers one line");
    assert!(
        said.contains("names something still to do"),
        "the word says the report names something a person acts on: {said}"
    );
    assert!(
        said.contains(name.as_str()),
        "the word names the slot a person typed: {said}"
    );
    // What: the same record after a finish that named nothing.
    // Why: "a clean finish stays silent" is the option the owner chose,
    // and a word that kept printing would make the line noise a person learns to skip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheFinishedRecord({ ..., namesWork: false }); expect(theFailedActsLineAWordSays(...)).toBeUndefined();
    // ```
    crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::write_the_finished_record(
        slot.fixture.common(),
        name.as_str(),
        clone,
        false,
    )
    .expect("the record lands");
    assert_eq!(
        the_failed_acts_line_a_word_says(&TheSlotAWordReads {
            common_dir: slot.fixture.common(),
            slot: name.as_str(),
        }),
        None,
        "a clean finish stays silent at both words"
    );
}
