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

/// What:
///  The parser that reads a printed command back as the words a shell gives the program,
///  the values every printed command of this crate is tried with,
///  and the two readers that take an assertion about one command's words.
/// Why:
///  A control that compared the printed text with a string it typed itself would prove only that the printer
///  prints what the printer prints,
///  so the words are read from the line the way a shell reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyValue, expectWords, commandOf } from '../../testing/aPrintedCommandAndItsWords.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    every_value,
    expect_words,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_sentence::{
    AReceiptNobodyCouldRead,
    TheActsLines,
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
/// which is `removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/forced_removal_words.rs`'s and the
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
        said: None,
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
        lines: TheActsLines::None,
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
        said.contains(&format!("git worktree remove -- {THE_SLOT}")),
        "the sentence names the removal that resumes the plan: {said}"
    );
    assert!(
        said.contains(&format!(
            "git monochromatic-git-policy-cli cancel-worktree-removal -- {THE_SLOT}"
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
        lines: TheActsLines::None,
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
        lines: TheActsLines::None,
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
        lines: TheActsLines::None,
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

/// What:
///  The two commands one sentence prints,
///  read from the line by the words each opens with.
/// Why:
///  A control that composed the commands itself would judge its own text instead of the text a person copies,
///  and both sentences print two of them,
///  so the reading is the same in each and lives here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandsOf = (said: string): [string, string] => [
///   commandOf(said, 'git worktree remove'),
///   commandOf(said, 'git monochromatic-git-policy-cli cancel-worktree-removal'),
/// ];
/// ```
fn the_two_commands(said: &str) -> [String; 2] {
    return [
        command_of(said, "git worktree remove"),
        command_of(
            said,
            "git monochromatic-git-policy-cli cancel-worktree-removal",
        ),
    ];
}

/// What:
///  The words the two commands must read back as,
///  for one slot.
/// Why:
///  One list says the whole set a person needs:
///  the program,
///  the words that end its options,
///  and the slot as exactly one word with exactly the bytes the function was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (slot: string): Buffer[][] => [
///   [...['git', 'worktree', 'remove', '--'].map(Buffer.from), Buffer.from(slot)],
///   [...['git', 'monochromatic-git-policy-cli', 'cancel-worktree-removal', '--'].map(Buffer.from), Buffer.from(slot)],
/// ];
/// ```
fn the_words(slot: &str) -> [Vec<Vec<u8>>; 2] {
    return [
        vec![
            b"git".to_vec(),
            b"worktree".to_vec(),
            b"remove".to_vec(),
            b"--".to_vec(),
            slot.as_bytes().to_vec(),
        ],
        vec![
            b"git".to_vec(),
            b"monochromatic-git-policy-cli".to_vec(),
            b"cancel-worktree-removal".to_vec(),
            b"--".to_vec(),
            slot.as_bytes().to_vec(),
        ],
    ];
}

/// What:
///  Every command the two sentences print names the slot as exactly one shell word,
///  with the two words that end each command's own options before it,
///  for every awkward value a slot may hold.
/// Why:
///  A slot is a folder name a person typed,
///  and printed bare a value with a space,
///  a quote,
///  a `$`,
///  a `;` or a line break reaches Git and this wrapper as several operands or as shell syntax,
///  while a value that begins with a dash reaches them as an option.
///  Measured on Git 2.56.1:
///  `git worktree remove -rf` read `-rf` as options and refused with its usage,
///  and `git worktree remove -- -rf` removed that worktree.
///  Both sentences are issue 6818's own report of the first two.
///  The words are read back from the printed line by the library's own test-only parser,
///  whose reading is held against a real shell's,
///  so the assertion is about the bytes a person copies,
///  never about what these functions meant to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const value of everyValue()) {
///   const slot = value.toString('utf8');
///   for (const said of [theFailedActsReceiptSentence({ slot, receipt, lines: undefined, linesPath }), theReceiptThatCouldNotBeRead({ slot, refusal })]) {
///     const commands = theTwoCommands(said);
///     const expected = theWords(slot);
///     expect(wordsOf(commands[0])).toEqual(expected[0]);
///     expect(wordsOf(commands[1])).toEqual(expected[1]);
///   }
/// }
/// ```
#[test]
fn every_command_the_two_sentences_print_names_the_slot_as_one_word() {
    let receipt: CloneMountReceipt = a_receipt(ReceiptOutcome::Failed, Some(THE_STEP), None);
    for value in every_value() {
        // What: the slot as these two sentences' own parameter carries it, a text.
        // Why:  a byte that is not UTF-8 reaches a text as the replacement character,
        //       so the word the sentence prints is the word this control must compare with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = value.toString('utf8'); // the replacement characters included
        // ```
        let slot: String = String::from_utf8_lossy(value.as_slice()).into_owned();
        let sentences: [(&str, String); 2] = [
            (
                "the sentence about a failed act",
                the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
                    slot: slot.as_str(),
                    receipt: &receipt,
                    lines: TheActsLines::None,
                    lines_path: THE_LINES_PATH.into(),
                }),
            ),
            (
                "the sentence about a file that is no receipt",
                the_receipt_that_could_not_be_read(&AReceiptNobodyCouldRead {
                    slot: slot.as_str(),
                    refusal: "the file at the clone's own name is not a forced act's answer",
                }),
            ),
        ];
        for (label, said) in sentences {
            let commands: [String; 2] = the_two_commands(said.as_str());
            let expected: [Vec<Vec<u8>>; 2] = the_words(slot.as_str());
            for (command, words) in commands.iter().zip(expected.iter()) {
                expect_words(command.as_str(), words).unwrap_or_else(|error| {
                    panic!("{label} about {value:?}: {error}\nsentence: {said}")
                });
            }
        }
    }
}
