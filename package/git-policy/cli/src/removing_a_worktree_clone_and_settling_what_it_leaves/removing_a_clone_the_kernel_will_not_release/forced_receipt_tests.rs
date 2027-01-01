//! What:
//!  Controls for the forced arm's receipt:
//!  a finished act files `done` under the unmount intent,
//!  a refusal files its own word in the failed step,
//!  the word is read back by the receipts folder's own reader,
//!  every refusal word fits the field the receipt allows,
//!  a filing a write stops half way leaves the answer and the lines that stood before it whole,
//!  and the folder both files stand in is the account's own.
//! Why:
//!  The wrapper decides what to print from this file alone,
//!  and a word the field cuts would be read back as another word,
//!  so both are shown here in a fixture folder this account owns,
//!  which is where the child of a forced removal files them.
//!  The file is a record the next command reads,
//!  so a write into the file itself would leave it empty or cut where the write stopped,
//!  and the answer an earlier act filed would be lost with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = refusalAnswer(guid, nonce, RefusalWord.HolderLocked, Some(EINVAL)); folder.publish(receiptOf(answer, boot, time));
//! ```

use super::{
    FilingRefusal,
    TheActsAnswer,
    file_the_receipt,
    receipt_of,
    refusal_answer,
    write_the_lines,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheForcedActsTrace;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::file_size_limit_child_test_support::{
    LIMITED_DIRECTORY_VARIABLE,
    run_child_under_file_size_limit,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    FAILED_STEP_MAXIMUM_BYTES,
    RefusalWord,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;

/// A canonical dataset GUID for a control's receipt.
fn a_dataset() -> DatasetGuid {
    return DatasetGuid::parse("18446744073709551615").expect("a canonical GUID");
}

/// The request's nonce.
fn a_nonce() -> RequestNonce {
    return RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
}

/// What:
///  The folder a forced act's trace is filed in,
///  under a fixture's own common Git directory,
///  and the two paths an answer is filed at.
/// Why:
///  The account owns the wrapper's record home and cannot write the handler's `/run` folder,
///  so a control files where the release files rather than under `/run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const traces = ForcedActTraces.home(fixture('forced_receipt_done'));
/// ```
fn a_traces(name: &str) -> ForcedActTraces {
    let directory: std::path::PathBuf = fixture(name);
    return traces_under(directory.as_path());
}

/// What:
///  The folder a forced act's trace is filed in,
///  under a common Git directory the caller names,
///  made as a fixture's own record home is.
/// Why:
///  A child of this test binary files under the common directory its parent names,
///  and a control that proves what the filing makes starts with no folder there at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const traces = ForcedActTraces.home(common); mkdirSync(traces.directory(), { recursive: true });
/// ```
fn traces_under(common: &std::path::Path) -> ForcedActTraces {
    let traces: ForcedActTraces = ForcedActTraces::home(common);
    std::fs::create_dir_all(traces.directory()).expect("the wrapper's own record home");
    return traces;
}

/// What:
///  The answer a control files first,
///  which a filing its write stops must leave standing.
/// Why:
///  A `refused` answer is what a forced act files when a step stopped it,
///  and a refusal is the widest text the act files:
///  its word and its errno are fields a `done` answer leaves as `none`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = refusalAnswer(aDataset(), aNonce(), RefusalWord.HolderLocked, Some(EINVAL));
/// ```
fn a_refused_answer() -> TheActsAnswer {
    return refusal_answer(
        a_dataset(),
        a_nonce(),
        RefusalWord::HolderLocked,
        Some(libc::EINVAL),
    );
}

/// The lines a control files first,
/// which a filing its write stops must leave standing.
fn the_lines_of_an_act() -> Vec<String> {
    return vec![
        String::from("the first holder was ended in its namespace"),
        String::from("the second holder refused the signal and was ended after the wait"),
    ];
}

/// The permission bits of a path,
/// without its file type.
#[cfg(unix)]
fn mode_of(path: &std::path::Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    return std::fs::symlink_metadata(path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o7777;
}

/// The two files and the request one clone's answer is filed with.
fn a_trace(traces: &ForcedActTraces) -> TheForcedActsTrace<'_> {
    return TheForcedActsTrace {
        receipt: Box::leak(traces.receipt_path(a_dataset()).into_boxed_path()),
        lines: Box::leak(traces.lines_path(a_dataset()).into_boxed_path()),
        nonce: "00112233445566778899aabbccddeeff",
    };
}

#[test]
fn a_finished_act_files_done_under_the_unmount_intent() {
    let traces: ForcedActTraces = a_traces("forced_receipt_done");
    let answer: TheActsAnswer = TheActsAnswer {
        dataset: a_dataset(),
        nonce: a_nonce(),
        outcome: ReceiptOutcome::Done,
        failed_step: None,
        errno: None,
    };
    file_the_receipt(a_trace(&traces), &answer).expect("the folder takes the answer");
    let read: CloneMountReceipt = traces
        .read_receipt(a_dataset())
        .expect("the folder reads its own receipt")
        .expect("the receipt is there");
    assert_eq!(read.outcome, ReceiptOutcome::Done);
    assert_eq!(
        read.operation,
        MountOperation::Unmount,
        "the forced act answers the standing unmount intent"
    );
    assert_eq!(read.nonce, a_nonce());
    assert_eq!(read.failed_step, None);
    let text: String = read.text();
    assert!(
        text.contains("failed-step none"),
        "a finished act names no failed step, and the file reads {text}"
    );
}

#[test]
fn a_refusal_files_its_own_word_in_the_failed_step() {
    let traces: ForcedActTraces = a_traces("forced_receipt_refused");
    let answer: TheActsAnswer = refusal_answer(
        a_dataset(),
        a_nonce(),
        RefusalWord::HolderLocked,
        Some(libc::EINVAL),
    );
    file_the_receipt(a_trace(&traces), &answer).expect("the folder takes the refusal");
    let read: CloneMountReceipt = traces
        .read_receipt(a_dataset())
        .expect("the folder reads its own refusal")
        .expect("the receipt is there");
    assert_eq!(read.outcome, ReceiptOutcome::Refused);
    assert_eq!(read.failed_step.as_deref(), Some("holder-locked"));
    assert_eq!(
        read.errno.as_deref(),
        Some("22"),
        "the errno travels as the receipt's own field, and it read {:?}",
        read.errno
    );
}

#[test]
fn every_refusal_word_fits_the_receipt_s_own_field() {
    let words: [RefusalWord; 8] = [
        RefusalWord::CallerProtectedHolds,
        RefusalWord::HolderUnendable,
        RefusalWord::HolderUnseen,
        RefusalWord::HolderBlind,
        RefusalWord::HolderLocked,
        RefusalWord::HolderStructural,
        RefusalWord::HolderHeld,
        RefusalWord::CallerGone,
    ];
    for word in words {
        let answer: TheActsAnswer = refusal_answer(a_dataset(), a_nonce(), word, None);
        let receipt: CloneMountReceipt = receipt_of(
            &answer,
            "b0b0b0b0-0000-4000-8000-000000000000",
            "2026-11-25T00:00:00.000-05:00",
        )
        .expect("every word fits the field");
        assert_eq!(receipt.failed_step.as_deref(), Some(word.word()));
        assert!(word.word().len() <= FAILED_STEP_MAXIMUM_BYTES);
        assert!(
            RefusalWord::parse(word.word()).is_some(),
            "the word the receipt carries is one the grammar reads back"
        );
    }
}

#[test]
fn a_word_the_field_would_cut_is_refused_rather_than_written() {
    let too_long: RefusalWord = RefusalWord::HolderUnendable;
    let receipt: CloneMountReceipt = receipt_of(
        &TheActsAnswer {
            dataset: a_dataset(),
            nonce: a_nonce(),
            outcome: ReceiptOutcome::Refused,
            failed_step: Some(too_long),
            errno: None,
        },
        "b0b0b0b0-0000-4000-8000-000000000000",
        "2026-11-25T00:00:00.000-05:00",
    )
    .expect("the design's longest word fits");
    assert_eq!(receipt.failed_step.as_deref(), Some(too_long.word()));
    let refusal: String = FilingRefusal::WordTooLong { word: "a-word-longer-than-the-field-holds-and-holds-and-holds-and-holds-and-holds-and-holds" }.to_string();
    assert!(
        refusal.contains("longer than the receipt"),
        "the refusal names the field's bound, and it read {refusal}"
    );
}

/// What:
///  A filing its write stops leaves the answer and the lines that stood before it whole,
///  and the next command reads that earlier answer rather than a file it cannot read.
/// Why:
///  The account's own file is what the next command prints from,
///  and a write into the file itself empties it before the new bytes land,
///  so a child ended between the truncate and its bytes is a file nobody can read
///  and the earlier answer is gone with it.
///  The child is this test binary under a file-size limit,
///  which is the privilege-free way to stop a write half way
///  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/file_size_limit_child_test_support.rs`):
///  it files the same two texts the parent filed,
///  so its own bytes are the room the earlier files filled and one byte short of it.
#[cfg(unix)]
#[test]
fn a_filing_its_write_stops_leaves_the_earlier_answer_and_lines_whole() {
    let common: std::path::PathBuf = fixture("forced-receipt-cut-short");
    let traces: ForcedActTraces = traces_under(common.as_path());
    let trace: TheForcedActsTrace<'_> = a_trace(&traces);
    file_the_receipt(trace, &a_refused_answer()).expect("the answer is filed first");
    write_the_lines(trace.lines, the_lines_of_an_act().as_slice())
        .expect("the lines are filed first");
    let answer_bytes: u64 = std::fs::metadata(trace.receipt)
        .expect("the answer's own file")
        .len();
    let lines_bytes: u64 = std::fs::metadata(trace.lines)
        .expect("the lines' own file")
        .len();
    // One byte short of the shorter of the two files, which neither text fits, so both writes stop.
    let room_both_files_exceed: u64 = answer_bytes.min(lines_bytes) - 1;
    let status: std::process::ExitStatus = run_child_under_file_size_limit(
        "removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::tests::child_files_what_stands_past_the_size_limit",
        room_both_files_exceed,
        common.as_path(),
    );
    assert!(
        status.success(),
        "the child's own filings must stop rather than publish, and it ended {status:?}"
    );
    let read: CloneMountReceipt = traces
        .read_receipt(a_dataset())
        .expect("the earlier answer's own file answers")
        .expect("the earlier answer still stands");
    assert_eq!(
        read.outcome,
        ReceiptOutcome::Refused,
        "the earlier answer is the one that stands"
    );
    assert_eq!(read.failed_step.as_deref(), Some("holder-locked"));
    assert_eq!(read.nonce, a_nonce());
    assert_eq!(
        traces.read_lines(a_dataset()),
        Ok(Some(the_lines_of_an_act())),
        "the lines that stood before the stopped filing are whole"
    );
}

/// Child of the control above:
///  file the answer and the lines that already stand,
///  in a process whose file-size limit its own bytes exceed.
/// Why:
///  The write is what stops,
///  so this child is ended where a kill between the truncate and the bytes would end it,
///  and the file the parent reads afterwards is the one that stood before.
#[cfg(unix)]
#[test]
#[ignore = "started as a child under a file-size limit by the control above"]
fn child_files_what_stands_past_the_size_limit() {
    let common: std::path::PathBuf = std::path::PathBuf::from(
        std::env::var_os(LIMITED_DIRECTORY_VARIABLE).expect("the directory this child files in"),
    );
    let traces: ForcedActTraces = traces_under(common.as_path());
    let trace: TheForcedActsTrace<'_> = a_trace(&traces);
    let answer: Result<(), FilingRefusal> = file_the_receipt(trace, &a_refused_answer());
    assert!(
        answer.is_err(),
        "a filing with no room for its own bytes must stop, and it answered {answer:?}"
    );
    let lines: Result<(), String> = write_the_lines(trace.lines, the_lines_of_an_act().as_slice());
    assert!(
        lines.is_err(),
        "a lines filing with no room for its own bytes must stop, and it answered {lines:?}"
    );
}

/// What:
///  The folder the act files in is the account's own,
///  mode `0700`,
///  as every folder of the wrapper's record home is.
/// Why:
///  A record of a removal is the account's and no other's,
///  and the folder is made by the first filing into it
///  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "its owner and its modes"),
///  so a fixture with no folder at all is what this control files into.
#[cfg(unix)]
#[test]
fn the_folder_the_act_files_in_is_the_accounts_own() {
    let common: std::path::PathBuf = fixture("forced-receipt-folder-mode");
    let traces: ForcedActTraces = ForcedActTraces::home(common.as_path());
    assert!(
        !traces.directory().exists(),
        "the filing is what makes the folder"
    );
    file_the_receipt(a_trace(&traces), &a_refused_answer()).expect("the answer is filed");
    assert_eq!(
        mode_of(traces.directory()),
        0o700,
        "the folder a forced act files in is the account's own"
    );
}

#[test]
fn the_boot_and_the_time_are_the_callers_and_not_read_again() {
    let answer: TheActsAnswer = TheActsAnswer {
        dataset: a_dataset(),
        nonce: a_nonce(),
        outcome: ReceiptOutcome::Failed,
        failed_step: Some(RefusalWord::HolderStructural),
        errno: Some(libc::EBUSY),
    };
    let receipt: CloneMountReceipt = receipt_of(
        &answer,
        "b0b0b0b0-0000-4000-8000-000000000000",
        "2026-11-25T00:00:00.000-05:00",
    )
    .expect("the answer is filed with the boot it was given");
    assert_eq!(receipt.boot, "b0b0b0b0-0000-4000-8000-000000000000");
    assert_eq!(receipt.time, "2026-11-25T00:00:00.000-05:00");
    assert_eq!(receipt.outcome, ReceiptOutcome::Failed);
}
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
