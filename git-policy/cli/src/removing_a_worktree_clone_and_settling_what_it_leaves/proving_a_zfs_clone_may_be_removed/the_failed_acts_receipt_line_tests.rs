//! What:
//!  The controls of the line a command prints about a forced act that stopped short:
//!  a failed receipt beside a standing plan,
//!  a settled plan,
//!  a receipt of an act that finished,
//!  a file that cannot be read and one that is no receipt,
//!  a receipt of another request,
//!  and the proof that no read writes anything.
//! Why:
//!  Each arm is a state the folder can answer with,
//!  and the answer a person reads is the only trace of the act once the shell
//!  that asked is gone
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Whether a failure in the detached child is printed by the next command",
//!  way B).
//!  The last control is the pick's own promise:
//!  "it stores nothing",
//!  so the listing of the receipts folder and of the plan folder and the bytes
//!  of every file in both are read before and after.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theFailedActsLine(plan, folder)).toBeDefined();
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    RECEIPT_KIND,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanFacts,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_line::{
    the_failed_acts_line,
    the_failed_acts_line_beside_a_plan_file,
};
use std::path::{
    Path,
    PathBuf,
};

/// The GUID a control's plan and its receipt are filed under.
///
/// Why:
///  A receipt's file name is the clone's GUID and nothing else,
///  so the two records meet at this one value.
const THE_CLONES_GUID: &str = "4815162342109876543";

/// The nonce the control's plan records as its unmount request's,
/// which the act runs under.
const THE_UNMOUNT_NONCE: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

/// Another request's nonce,
/// which is no answer to this plan.
const ANOTHER_REQUESTS_NONCE: &str = "6f1c9d2a7b4e40a1b8c1d3e5f7091a2b";

/// The word the act's child files for a plan it could not reread.
///
/// Why:
///  It is the crate's own word and not a control's invention:
///  `removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/forced_removal_words.rs` declares it and
///  `the_detached_child.rs` files it where the plan does not reread.
///  A control of the reader needs a step word the act really writes,
///  so this is that word as the receipt carries it.
const THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN: &str = "holder-blind";

/// The two moments a receipt of a control's act carries.
const THE_ACTS_TIME: &str = "2026-11-29T19:07:09-05:00";
/// The boot the control's act ran in.
const THE_ACTS_BOOT: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";

/// The slot this control's plan is about,
/// which the sentence a person reads names.
const THE_SLOT: &str = "topic";

/// What:
///  One fixture's plan,
///  its receipts folder and the slot it is about.
/// Why:
///  The three travel together,
///  because every control reads the line for one plan,
///  and changes only the file in the folder beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APlanAndItsFolder = { root: string; plan: DestructionPlan; traces: ForcedActTraces };
/// ```
struct APlanAndItsFolder {
    /// The fixture's own directory,
    /// which holds both folders.
    root: PathBuf,
    /// The plan this slot's removal left standing.
    plan: DestructionPlan,
    /// The folder the act files its answer in,
    /// which is the wrapper's own record home under the fixture.
    traces: ForcedActTraces,
}

impl APlanAndItsFolder {
    /// One plan over a fresh fixture,
    /// with the wrapper's own record home beside it,
    /// which the account running the control owns.
    ///
    /// Why:
    ///  A forced act files its answer in that home and in no folder of the handler's,
    ///  so a control reads the same place the release reads.
    fn in_a_fixture(name: &str) -> APlanAndItsFolder {
        let root: PathBuf = fixture(name);
        let traces: ForcedActTraces = ForcedActTraces::home(root.as_path());
        std::fs::create_dir_all(traces.directory()).expect("the fixture's record home");
        let plan_path: PathBuf = plant_the_plan(root.as_path());
        let plan: DestructionPlan =
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan_at(
                plan_path.as_path(),
                plan_path
                    .file_name()
                    .and_then(|filed_under| return filed_under.to_str()),
            )
            .expect("the planted plan reads back");
        return APlanAndItsFolder {
            root,
            plan,
            traces,
        };
    }

    /// The plan's own file,
    /// which is the path a command's slot reading holds.
    fn plan_path(&self) -> PathBuf {
        return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
            self.root.as_path(),
        )
        .join(self.plan.facts.clone_guid.file_name());
    }

    /// File one answer at the place the release files it.
    ///
    /// Why:
    ///  The file the line reads is the one path the release names,
    ///  so a control writes the answer's own text there and nothing else.
    fn file(
        &self,
        receipt: &CloneMountReceipt,
    ) {
        std::fs::write(self.traces.receipt_path(receipt.dataset), receipt.text())
            .expect("the answer the control files lands where the release reads it");
    }

    /// File the lines the act's own steps made beside its answer.
    fn file_lines(
        &self,
        lines: &[&str],
    ) {
        let held: Vec<String> = lines
            .iter()
            .map(|line| return String::from(*line))
            .collect();
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt::write_the_lines(
            self.traces.lines_path(self.plan.facts.clone_guid).as_path(),
            held.as_slice(),
        )
        .expect("the lines land where the release reads them");
    }

    /// Every entry of the two folders,
    /// with every byte of every file,
    /// for a control to compare before and after a read.
    ///
    /// Why:
    ///  "It stores nothing" is a claim about two folders and the files in them,
    ///  and a listing alone would miss a rewrite that kept the name.
    fn every_entry_and_byte(&self) -> Vec<String> {
        let mut kept: Vec<String> = Vec::new();
        for folder in [
            self.traces.directory().to_path_buf(),
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
                self.root.as_path(),
            ),
        ] {
            let mut names: Vec<PathBuf> = Vec::new();
            for entry in std::fs::read_dir(folder.as_path())
                .expect("the folder the line reads is one the control made")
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
                        .expect("the file the line read is one the control wrote")
                ));
            }
        }
        return kept;
    }
}

/// Plant one plan whose head still stands,
/// and answer the file it landed in.
///
/// Why:
///  The plan is the state the pick names:
///  a line is printed while the plan stands,
///  and no longer once it is ended,
///  so a control's subject is which file is in the plan folder.
fn plant_the_plan(root: &Path) -> PathBuf {
    let folder: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder::open_or_create(
            root,
        )
        .expect("the fixture's plan folder opens");
    return folder
        .publish(&DestructionPlan {
            facts: PlanFacts {
                run: RequestNonce::parse(ANOTHER_REQUESTS_NONCE).expect("the run nonce reads"),
                owner: String::from("48213:linux:9481733"),
                started: String::from(THE_ACTS_TIME),
                clone_dataset: String::from("tank/clones/topic"),
                clone_guid: the_guid(),
                clone_createtxg: 17,
                origin_dataset: String::from("tank/checkouts/checkout"),
                origin_dataset_guid: the_guid(),
                origin_snapshot: String::from("tank/checkouts/checkout@origin"),
                origin_snapshot_guid: the_guid(),
                origin_snapshot_createtxg: 15,
                registration_id: Vec::from(THE_SLOT.as_bytes()),
                admin: String::from("2049:131081:1763750412:987654321"),
                target: root.join(".claude").join("worktrees").join(THE_SLOT),
                unmount_nonce: RequestNonce::parse(THE_UNMOUNT_NONCE)
                    .expect("the unmount nonce reads"),
                unmount_mount_id: None,
            },
            head: HeadWord::Present,
            attempts: Vec::new(),
        })
        .expect("the planted plan is one this build's reader accepts");
}

/// The clone's GUID as a value the receipt's file name is built from.
fn the_guid() -> DatasetGuid {
    return DatasetGuid::parse(THE_CLONES_GUID).expect("the fixture's GUID is canonical");
}

/// The nonce one receipt carries.
fn a_nonce(text: &str) -> RequestNonce {
    return RequestNonce::parse(text).expect("the fixture's nonce is canonical");
}

/// One receipt of the act this plan names.
///
/// Why:
///  Every field is the one a child of this plan's act would file:
///  the clone's GUID on the file,
///  the plan's unmount nonce,
///  an unmount operation,
///  and the step and errno a refusal names.
fn a_receipt(
    outcome: ReceiptOutcome,
    failed_step: Option<&str>,
    nonce: &str,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: the_guid(),
        operation: MountOperation::Unmount,
        nonce: a_nonce(nonce),
        outcome,
        mount: None,
        failed_step: failed_step.map(|word| return String::from(word)),
        // What: the errno the grammar allows on this outcome, which is none on an act that finished.
        // Why:  a `done` receipt that carried an errno is one this build's own reader refuses, so the file would say nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // errno: outcome === 'done' ? undefined : String(EACCES),
        // ```
        errno: match outcome {
            ReceiptOutcome::Done => None,
            _stopped_short => Some(libc::EACCES).map(|number| return number.to_string()),
        },
        boot: String::from(THE_ACTS_BOOT),
        time: String::from(THE_ACTS_TIME),
        said: None,
    };
}

/// A failed receipt beside a standing plan is one line,
/// and it names the slot,
/// the step the act stopped at and the command that answers it.
#[test]
fn a_failed_receipt_beside_a_standing_plan_is_one_line_naming_the_slot_the_step_and_the_command() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("failed-act-line");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    let line: String = the_failed_acts_line(&fixture.plan, &fixture.traces)
        .expect("a failed receipt beside a standing plan is a line");
    assert!(
        line.contains(THE_SLOT),
        "the line names the slot a person types: {line}"
    );
    assert!(
        line.contains(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        "the line names the step the act stopped at: {line}"
    );
    assert!(
        line.contains(&format!("git worktree remove -- {THE_SLOT}")),
        "the line names the command that resumes the plan: {line}"
    );
    assert!(
        !line.contains('\n'),
        "the line is one line, because two lines would be a line this program never wrote: {line}"
    );
}

/// The same line is printed on every command until the plan is settled,
/// which needs no state to know.
#[test]
fn the_same_line_comes_back_on_every_read_while_the_plan_stands() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("failed-act-line-twice");
    fixture.file(&a_receipt(
        ReceiptOutcome::Refused,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    let first: Option<String> = the_failed_acts_line(&fixture.plan, &fixture.traces);
    let second: Option<String> = the_failed_acts_line(&fixture.plan, &fixture.traces);
    assert_eq!(
        first, second,
        "two commands that read the same slot read the same receipt, so the second says what the first said"
    );
    assert!(first.is_some(), "both commands say the line");
}

/// A settled plan prints nothing,
/// because the receipt is read from the plan that stands and no plan stands.
#[test]
fn a_settled_plan_prints_nothing() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("settled-plan-line");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    let plan_path: PathBuf = fixture.plan_path();
    std::fs::remove_file(plan_path.as_path()).expect("the settled plan's file goes");
    assert_eq!(
        the_failed_acts_line_beside_a_plan_file(plan_path.as_path(), &fixture.traces),
        None,
        "a plan a removal ended is no state, so the receipt beside it is read by nothing"
    );
}

/// A receipt of an act that succeeded prints nothing.
#[test]
fn a_receipt_of_an_act_that_succeeded_prints_nothing() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("done-act-line");
    fixture.file(&a_receipt(ReceiptOutcome::Done, None, THE_UNMOUNT_NONCE));
    assert_eq!(
        the_failed_acts_line(&fixture.plan, &fixture.traces),
        None,
        "an act that finished is no news for the next command"
    );
}

/// A file that is no receipt is said to be so,
/// and a command it meets is stopped by nothing.
#[test]
fn a_file_that_is_not_a_receipt_is_said_to_be_so() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("not-a-receipt-line");
    let entry: PathBuf = fixture.traces.receipt_path(fixture.plan.facts.clone_guid);
    std::fs::write(entry.as_path(), "v1\nkind something-else\n")
        .expect("the control writes the file the line must refuse");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(entry.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the receipt's designed mode");
    let line: String = the_failed_acts_line(&fixture.plan, &fixture.traces)
        .expect("a file no reader can read as a receipt is said to be so");
    assert!(
        line.contains("cannot be read as one"),
        "the line says the file is no receipt: {line}"
    );
    assert!(
        line.contains(RECEIPT_KIND) || line.contains(&fixture.plan.facts.clone_guid.file_name()),
        "the line names the file the read refused: {line}"
    );
}

/// A clone whose act filed no answer prints nothing,
/// which is every slot a forced act never touched.
///
/// Why:
///  A command that read the slot would otherwise say that a file no act ever made could not be read,
///  and the healthiest state of the machine is the one every unrelated command meets.
#[test]
fn a_clone_that_filed_no_answer_prints_nothing() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("no-answer-file-line");
    assert_eq!(
        the_failed_acts_line(&fixture.plan, &fixture.traces),
        None,
        "a slot a forced act never touched says nothing"
    );
    assert!(
        !fixture
            .traces
            .receipt_path(fixture.plan.facts.clone_guid)
            .exists(),
        "the read made no file, because this line writes nothing"
    );
}

/// A receipt of another request is no answer to this plan.
#[test]
fn a_receipt_of_another_request_is_not_printed() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("another-request-line");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        ANOTHER_REQUESTS_NONCE,
    ));
    assert_eq!(
        the_failed_acts_line(&fixture.plan, &fixture.traces),
        None,
        "a receipt that answers another request is another run's, so this plan says nothing about it"
    );
}

/// A receipt of another slot is not printed,
/// because a receipt is filed under its own clone's GUID and no other name.
#[test]
fn a_receipt_of_another_slot_is_not_printed() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("another-slot-line");
    let mut other: CloneMountReceipt = a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    );
    other.dataset = DatasetGuid::parse("11050373805378911967").expect("a canonical GUID");
    fixture.file(&other);
    assert_eq!(
        the_failed_acts_line(&fixture.plan, &fixture.traces),
        None,
        "another slot's receipt is filed under another GUID, so this slot's plan reads none of it"
    );
}

/// Reading the line writes nothing:
/// the two folders' listings and every file's bytes are what they were.
#[test]
fn the_read_stores_nothing() {
    let fixture: APlanAndItsFolder =
        APlanAndItsFolder::in_a_fixture("failed-act-line-stores-nothing");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    let before: Vec<String> = fixture.every_entry_and_byte();
    let _first: Option<String> = the_failed_acts_line(&fixture.plan, &fixture.traces);
    let _second: Option<String> =
        the_failed_acts_line_beside_a_plan_file(fixture.plan_path().as_path(), &fixture.traces);
    let after: Vec<String> = fixture.every_entry_and_byte();
    assert_eq!(
        before, after,
        "no marker records that the line was printed, and no file is moved or rewritten"
    );
}

/// What:
///  A failed answer's line names the file the act's own lines stand in,
///  and says how many the act made.
/// Why:
///  The answer names one bounded word and no holder and no step,
///  so a person who is owed the act's own sentences must be told where they are
///  (the alpha.58 read's finding 5).
#[test]
fn the_line_names_the_file_the_acts_own_lines_stand_in() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("failed-act-lines-file");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    fixture.file_lines(&[
        "two forces were given, so this removal ended the holder namespace 4026531840 holds it at /slot (exited-after-the-ask)",
        "the removal stopped at the head destroy",
    ]);
    let line: String = the_failed_acts_line(&fixture.plan, &fixture.traces)
        .expect("a failed answer beside a standing plan is a line");
    let lines_path: String = fixture
        .traces
        .lines_path(fixture.plan.facts.clone_guid)
        .display()
        .to_string();
    assert!(
        line.contains(lines_path.as_str()),
        "the line names the file the act's lines stand in ({lines_path}): {line}"
    );
    assert!(
        line.contains('2'.to_string().as_str()) && line.contains("lines"),
        "the line says how many the act made: {line}"
    );
    assert!(
        !line.contains('\n'),
        "the whole sentence is still one line: {line}"
    );
}

/// What:
///  A lines file that stands and cannot be read is named with the reader's own reason,
///  and the line no longer says the act filed none.
/// Why:
///  A file past the reader's bound or one the account may not read is a file the act did write,
///  so a sentence answering it as "the act filed no lines" is wrong about the act
///  (`doc/handover/questions-for-the-owner.md`,
///  the section on a lines file that stands and cannot be read,
///  which round C7 settles).
#[test]
fn a_lines_file_that_cannot_be_read_is_named_with_the_readers_reason() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("failed-act-lines-unreadable");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    // What: a lines file longer than the reader's own bound,
    // which the reader refuses whole.
    // Why: a file one account may not read cannot be made by the account itself,
    // so the bound is the state this control reaches as the account it runs as.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(linesPath, 'a\n'.repeat(400_000));   // past LINES_LIMIT
    // ```
    let long: String = "a\n".repeat(
        usize::try_from(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::LINES_LIMIT,
        )
        .expect("the reader's bound fits this machine")
            / 2
            + 1,
    );
    std::fs::write(
        fixture
            .traces
            .lines_path(fixture.plan.facts.clone_guid)
            .as_path(),
        long.as_str(),
    )
    .expect("the control writes its own file");
    let line: String = the_failed_acts_line(&fixture.plan, &fixture.traces)
        .expect("a failed answer beside a standing plan is a line");
    let lines_path: String = fixture
        .traces
        .lines_path(fixture.plan.facts.clone_guid)
        .display()
        .to_string();
    assert!(
        !line.contains("filed no lines of its own"),
        "the line no longer says the act filed none: {line}"
    );
    assert!(
        line.contains(lines_path.as_str()),
        "the line carries the reader's own reason, which names {lines_path}: {line}"
    );
    assert!(
        line.contains("could not be read"),
        "the line says the file could not be read: {line}"
    );
}

/// What:
///  An act that filed an answer and no lines is said to have filed none,
///  and names the file that would have held them.
/// Why:
///  A path a person derives is a path they guess at,
///  and a file that is absent is not an act that made no line.
#[test]
fn an_act_that_filed_no_lines_says_so_and_names_the_file() {
    let fixture: APlanAndItsFolder = APlanAndItsFolder::in_a_fixture("failed-act-no-lines");
    fixture.file(&a_receipt(
        ReceiptOutcome::Failed,
        Some(THE_WORD_A_CHILD_FILES_FOR_A_BLIND_PLAN),
        THE_UNMOUNT_NONCE,
    ));
    let line: String = the_failed_acts_line(&fixture.plan, &fixture.traces)
        .expect("a failed answer beside a standing plan is a line");
    assert!(
        line.contains("filed no lines of its own"),
        "the line says the act filed none: {line}"
    );
    assert!(
        line.contains(
            fixture
                .traces
                .lines_path(fixture.plan.facts.clone_guid)
                .display()
                .to_string()
                .as_str()
        ),
        "and names the file that would have held them: {line}"
    );
}
