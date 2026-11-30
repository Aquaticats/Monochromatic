//! What:
//!  The controls of the two sentences a person reads about a forced act:
//!  the one naming the slot,
//!  what the receipt says the act came to and at which step,
//!  and the two commands that answer it,
//!  and the one about a file that is no receipt.
//! Why:
//!  A sentence is what a person acts on,
//!  so each is read back whole rather than by a fragment,
//!  and the escaping of the act's own words is held here,
//!  because the word a receipt carries is the act's own text,
//!  which this program only prints
//!  (`AGENTS.md` rule `SYB`,
//!  and `foundation/shown_so_it_cannot_rewrite_the_line.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theFailedActsReceiptSentence({ slot, receipt })).toContain(slot);
//! ```

use crate::worktree_clone_mount_protocol::clone_mount_intent::MountOperation;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use crate::worktree_clone_removal_proof_and_plan::the_failed_acts_receipt_sentence::{
    AReceiptNobodyCouldRead,
    TheActsReceiptAsAPersonReadsIt,
    the_failed_acts_receipt_sentence,
    the_receipt_that_could_not_be_read,
};

/// The slot the sentence names,
/// which is the word a person typed.
const THE_SLOT: &str = "topic";

/// The file the act's own lines stand in,
/// which is the clone's GUID in the wrapper's record home and a suffix of its own.
const THE_LINES_PATH: &str = "/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/4815162342109876543.forced-act-lines";

/// The step word a refusal files,
/// which is `worktree_clone_forced_removal/forced_removal_words.rs`'s and the
/// step `the_detached_child.rs` files where it could not reread the plan.
const THE_STEP: &str = "holder-blind";

/// One receipt of a forced act that a control's sentence reads.
///
/// Why:
///  Every field but the outcome and the step is the same in each arm,
///  so one builder keeps the arm's own subject in the arm.
fn a_receipt(
    outcome: ReceiptOutcome,
    failed_step: Option<&str>,
    errno: Option<i32>,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: DatasetGuid::parse("4815162342109876543").expect("a canonical GUID"),
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse("0a1b2c3d4e5f60718293a4b5c6d7e8f9").expect("a canonical nonce"),
        outcome,
        mount: None,
        failed_step: failed_step.map(|word| return String::from(word)),
        errno: errno.map(|number| return number.to_string()),
        boot: String::from("a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"),
        time: String::from("2026-11-29T19:07:09-05:00"),
    };
}

/// The sentence names the slot,
/// the step and the two commands that answer it,
/// and it is one line.
#[test]
fn the_sentence_names_the_slot_the_step_and_the_two_commands() {
    let receipt: CloneMountReceipt =
        a_receipt(ReceiptOutcome::Failed, Some(THE_STEP), Some(libc::EACCES));
    let said: String = the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
        slot: THE_SLOT,
        receipt: &receipt,
        lines: None,
        lines_path: THE_LINES_PATH.into(),
    });
    assert!(
        said.contains(THE_SLOT),
        "the sentence names the slot: {said}"
    );
    assert!(
        said.contains(THE_STEP),
        "the sentence names the step: {said}"
    );
    assert!(
        said.contains(&format!("git worktree remove {THE_SLOT}")),
        "the sentence names the removal that resumes the plan: {said}"
    );
    assert!(
        said.contains(&format!(
            "git monochromatic-git-policy-cli cancel-worktree-removal {THE_SLOT}"
        )),
        "the sentence names the command that puts the clone back: {said}"
    );
    assert!(
        said.contains(&libc::EACCES.to_string()),
        "the sentence names the errno the act's own call answered: {said}"
    );
    assert!(!said.contains('\n'), "the sentence is one line: {said}");
}

/// What:
///  The sentence says what the step word means,
///  that a clone still held needs two forces,
///  and that neither command restores a process the act ended.
/// Why:
///  A person read `holder-unendable` with no meaning,
///  was offered a removal that at no force ends no holder,
///  and was told the cancel command puts the clone back,
///  without being told that the processes the act ended stay ended
///  (the alpha.58 read's Finding 10).
#[test]
fn the_sentence_says_what_the_step_word_means_and_what_the_commands_do_not_restore() {
    let receipt: CloneMountReceipt =
        a_receipt(ReceiptOutcome::Failed, Some(THE_STEP), Some(libc::EBUSY));
    let said: String = the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
        slot: THE_SLOT,
        receipt: &receipt,
        lines: None,
        lines_path: THE_LINES_PATH.into(),
    });
    for expected in [
        "is the act's own name for the step that stopped it",
        "a removal that carries fewer than two forces ends no holder, so a clone that is still held needs `--force --force`",
        "neither command restores a process the act ended",
    ] {
        assert!(
            said.contains(expected),
            "the sentence says {expected:?}: {said}"
        );
    }
}

/// A step the act chose cannot rewrite the line it lands in.
#[test]
fn a_step_that_holds_an_escape_cannot_rewrite_the_line() {
    let receipt: CloneMountReceipt =
        a_receipt(ReceiptOutcome::Refused, Some("a\u{1b}[2Kb`c"), None);
    let said: String = the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
        slot: THE_SLOT,
        receipt: &receipt,
        lines: None,
        lines_path: THE_LINES_PATH.into(),
    });
    assert!(
        !said.contains('\u{1b}'),
        "the escape byte the act chose is written as an escape: {said}"
    );
    assert!(
        !said.contains('\n'),
        "the act's own text starts no line: {said}"
    );
}

/// An act that named no step and answered no errno is said as that.
#[test]
fn an_act_that_named_no_step_says_so() {
    let receipt: CloneMountReceipt = a_receipt(ReceiptOutcome::Failed, None, None);
    let said: String = the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
        slot: THE_SLOT,
        receipt: &receipt,
        lines: None,
        lines_path: THE_LINES_PATH.into(),
    });
    assert!(
        said.contains("at no step it named"),
        "the sentence says the receipt named no step: {said}"
    );
    assert!(
        said.contains("and no errno"),
        "the sentence says the act answered no errno: {said}"
    );
}

/// A file that is no receipt is said to be so,
/// with what the read answered and one line of it.
#[test]
fn a_file_that_is_no_receipt_is_said_to_be_so() {
    let said: String = the_receipt_that_could_not_be_read(&AReceiptNobodyCouldRead {
        slot: THE_SLOT,
        refusal: "the file at the clone's own name is not a forced act's answer",
    });
    assert!(
        said.contains(THE_SLOT),
        "the sentence names the slot: {said}"
    );
    assert!(
        said.contains("cannot be read as one"),
        "the sentence says the file is no receipt: {said}"
    );
    assert!(
        said.contains("stops nothing"),
        "the sentence says no command is stopped: {said}"
    );
    assert!(!said.contains('\n'), "the sentence is one line: {said}");
}
