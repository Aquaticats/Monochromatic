//! Controls for the folder a forced act's trace is filed in:
//! the two names it holds,
//! the answer read back through the receipt's own reader,
//! the lines read back one by one,
//! and the account's own folder they stand in.
//! Why:
//!  The read is what the next command prints from,
//!  and a reader that trusted a file it could not parse would print a line about an act nobody made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const traces = ForcedActTraces.home(commonDir);
//! expect(traces.readReceipt(guid)).toBeUndefined();
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use std::path::PathBuf;

/// What:
///  The answer one control files and reads back.
/// Why:
///  Every field the control asserts is a value it stated here,
///  so the round trip proves the writer and the reader agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = { dataset, nonce, outcome: 'failed', failedStep: 'holder-unendable', errno: undefined };
/// ```
fn an_answer() -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::TheActsAnswer{
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::TheActsAnswer {
        dataset: a_dataset(),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce"),
        outcome: ReceiptOutcome::Failed,
        failed_step: Some(crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord::HolderUnendable),
        errno: None,
    };
}

/// A canonical dataset GUID a control files under.
fn a_dataset() -> DatasetGuid {
    return DatasetGuid::parse("18446744073709551615").expect("a canonical GUID");
}

/// What:
///  The folder a forced act's trace is filed in is the wrapper's own record home,
///  so it is the account's and not `/run`.
/// Why:
///  An account without privilege can neither make nor write the handler's `/run` folder,
///  which is why every filing of the child failed there
///  (the alpha.58 read's finding 5).
#[test]
fn the_traces_live_in_the_wrappers_own_record_home() {
    let common: PathBuf = fixture("forced-act-traces-home");
    let traces: ForcedActTraces = ForcedActTraces::home(common.as_path());
    assert_eq!(
        traces.directory(),
        common
            .join("monochromatic-git-policy-cli")
            .join("worktree-clones")
            .join("v1")
            .join("forced-acts")
            .as_path(),
        "the trace stands in a folder of its own under the wrapper's record home"
    );
    assert!(
        !traces.directory().starts_with("/run"),
        "and not in the handler's folder under /run"
    );
    remove(common.as_path());
}

/// What:
///  A clone that filed no answer reads as nothing,
///  which is the ordinary answer of every slot a forced act never touched.
/// Why:
///  A reader that refused on the absent file would stop every command of a repository whose removal was never forced.
#[test]
fn a_clone_that_filed_no_answer_reads_as_nothing() {
    let common: PathBuf = fixture("forced-act-traces-absent");
    let traces: ForcedActTraces = ForcedActTraces::home(common.as_path());
    assert_eq!(
        traces.read_receipt(a_dataset()),
        Ok(None),
        "no answer stands for this clone"
    );
    assert_eq!(
        traces.read_lines(a_dataset()),
        Ok(None),
        "and no lines stand for it either"
    );
    remove(common.as_path());
}

/// What:
///  The answer and the lines are read back as the values that were written,
///  and the lines keep their order.
/// Why:
///  The sentence a person reads names the step the answer carries,
///  and the lines say which holders were ended in the order the act ended them.
#[test]
fn the_answer_and_the_lines_read_back_as_what_was_written() {
    let common: PathBuf = fixture("forced-act-traces-round-trip");
    std::fs::create_dir_all(
        common
            .join("monochromatic-git-policy-cli")
            .join("worktree-clones")
            .join("v1"),
    )
    .expect("the record home");
    let traces: ForcedActTraces = ForcedActTraces::home(common.as_path());
    crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::file_the_receipt(
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheForcedActsTrace {
            receipt: Box::leak(traces.receipt_path(a_dataset()).into_boxed_path()),
            lines: Box::leak(traces.lines_path(a_dataset()).into_boxed_path()),
            nonce: "00112233445566778899aabbccddeeff",
        },
        &an_answer(),
    )
    .expect("the answer is filed");
    crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::write_the_lines(
        traces.lines_path(a_dataset()).as_path(),
        &[
            String::from("the first holder was ended"),
            String::from("the second holder was ended"),
        ],
    )
    .expect("the lines are written");
    assert_eq!(
        traces.read_lines(a_dataset()),
        Ok(Some(vec![
            String::from("the first holder was ended"),
            String::from("the second holder was ended"),
        ])),
        "the lines read back in the order the act made them"
    );
    // What: the answer's own fields, which are the ones the act stated.
    // Why:  the boot and the time are read where the answer is filed,
    //  so a control asserts the facts the act named and not the whole file's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = traces.readReceipt(guid); expect(read.outcome).toBe('failed');
    // ```
    let read: CloneMountReceipt = traces
        .read_receipt(a_dataset())
        .expect("the answer's own file answers")
        .expect("the answer stands");
    assert_eq!(read.dataset, a_dataset(), "the answer names the clone");
    assert_eq!(read.outcome, ReceiptOutcome::Failed);
    assert_eq!(read.failed_step.as_deref(), Some("holder-unendable"));
    assert_eq!(read.nonce.as_str(), "00112233445566778899aabbccddeeff");
    remove(common.as_path());
}
