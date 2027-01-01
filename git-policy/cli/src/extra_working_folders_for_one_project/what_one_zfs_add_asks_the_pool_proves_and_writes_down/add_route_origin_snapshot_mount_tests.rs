//! What:
//!  Unit controls of the account half's origin snapshot mount request:
//!  the private path it expects the mount at,
//!  and the request text it writes reaching the root half's own grammar unchanged.
//! Why:
//!  The mount itself needs a ZFS guest's kernel,
//!  and a request text the root half refuses would send every add back to today's order,
//!  so the one string this half builds is read through the root half's reader here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(parse_request(request_text(r)).nonce).toEqual(r.nonce);
//! ```

use super::super::add_route_origin_snapshot_receipts::{
    ReceiptLook,
    fresh_answer,
    origin_snapshot_mount_path,
    receipt_look_of,
    wait_for_the_receipt_with,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{
    THE_WAIT_CEILING,
    TheRequestsLiveness,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::ReceiptsRefusal;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_MOUNTS_FOLDER;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::{
    OriginSnapshotMountRequest,
    parse_request,
    request_text,
    root_half_help_names_the_request,
};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// One request the add writes for its own snapshot,
/// with every field a real add fills.
fn a_request_of_one_add() -> OriginSnapshotMountRequest {
    return OriginSnapshotMountRequest {
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse("0123456789abcdef0123456789abcdef")
            .expect("a thirty-two digit hexadecimal nonce is the grammar's own shape"),
        dataset_guid: DatasetGuid::parse("9007199254740993")
            .expect("a canonical decimal dataset GUID is the grammar's own shape"),
        snapshot_guid: DatasetGuid::parse("9007199254740995")
            .expect("a canonical decimal snapshot GUID is the grammar's own shape"),
        snapshot_createtxg: 1234567,
        account: 1000,
        owner_pid: 4194304,
        owner_birth: String::from("1234567890"),
    };
}

/// The private path hangs below the handler's own mounts folder,
/// named by the add's nonce.
#[test]
fn the_private_mount_path_is_the_nonce_below_the_mounts_folder() {
    assert_eq!(
        origin_snapshot_mount_path("0123456789abcdef0123456789abcdef"),
        PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER)
            .join("0123456789abcdef0123456789abcdef")
            .join("snapshot"),
        "the account reads the snapshot at the path the root half mounts it at, inside the add's nonce folder"
    );
}

/// The request the add writes is read back by the root half's own reader as the same request,
/// and fits the grammar's byte bound.
#[test]
fn the_request_the_add_writes_round_trips_through_the_root_half_reader() {
    let request: OriginSnapshotMountRequest = a_request_of_one_add();
    let text: String = request_text(&request);
    assert!(
        text.len() <= 224,
        "the written request is {} bytes, and the root half reads at most 224: {text}",
        text.len()
    );
    assert_eq!(
        parse_request(text.as_str()).expect("the root half reads the request the add wrote"),
        request,
        "every field the add writes reaches the root half unchanged"
    );
}

/// An absent results folder is no answer yet,
/// and another refusal stays a foreign answer.
/// Why:
///  `/run` is empty after each boot,
/// so the first add's wait meets no folder and must wait its bound;
///  a folder with the wrong mode or owner is still an answer the add reports at once.
#[test]
fn an_absent_results_directory_is_no_answer_yet_and_another_refusal_is_foreign() {
    let dataset: DatasetGuid =
        DatasetGuid::parse("9007199254740993").expect("a canonical decimal GUID");
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    let absent: ReceiptLook = receipt_look_of(
        dataset,
        nonce,
        MountOperation::Mount,
        Err(ReceiptsRefusal::DirectoryAbsent {
            path: PathBuf::from("/run/git-worktree-origin-snapshot-mount-results"),
        }),
    );
    assert!(
        matches!(absent, ReceiptLook::None),
        "an absent results directory is no answer yet"
    );
    let other: ReceiptLook = receipt_look_of(
        dataset,
        nonce,
        MountOperation::Mount,
        Err(ReceiptsRefusal::DirectoryMode {
            path: PathBuf::from("/run/git-worktree-origin-snapshot-mount-results"),
            found: 0o700,
        }),
    );
    assert!(
        matches!(other, ReceiptLook::Foreign(_)),
        "every other refusal stays a foreign answer"
    );
}

/// What:
///  The origin snapshot receipt wait accepts a receipt filed after its old bound while the pool's current group writes slowly.
/// Why:
///  The owner's report of 2026-12-26 has the pool's three write rounds of 18.7,
///  30.2 and 15.0 s,
///  and this wait had only its bound.
#[test]
fn a_receipt_after_the_bound_is_accepted_while_the_pool_writes_slowly() {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
        CloneMountReceipt,
        ReceiptOutcome,
    };
    let root: PathBuf = fixture("origin-receipt-alive-round");
    let proc_root: PathBuf = root.join("proc");
    let kstat_root: PathBuf = root.join("kstat");
    let results: PathBuf = root.join("results");
    std::fs::create_dir_all(proc_root.as_path()).expect("the stand-in /proc");
    std::fs::create_dir_all(kstat_root.join("one").as_path()).expect("the stand-in pool");
    std::fs::create_dir_all(results.as_path()).expect("the results folder");
    std::fs::set_permissions(results.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the results folder mode");
    std::fs::write(proc_root.join("uptime").as_path(), "100.00 100.00\n")
        .expect("the stand-in uptime");
    std::fs::write(
        kstat_root.join("one").join("txgs").as_path(),
        "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n1 70000000000 S 0 0 0 0 0 10000000000 0 0 0\n",
    )
    .expect("the stand-in txgs");
    let probe: TheRequestsLiveness<'_> = TheRequestsLiveness {
        kstat_root: kstat_root.as_path(),
        proc_root: proc_root.as_path(),
        root_half_program: "/nonexistent-root-half",
        pool: String::from("one"),
        ceiling: THE_WAIT_CEILING,
    };
    let dataset: DatasetGuid = DatasetGuid::parse("9007199254740993").expect("guid");
    let nonce: RequestNonce =
        RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("nonce");
    let receipt: CloneMountReceipt = CloneMountReceipt {
        dataset,
        operation: MountOperation::Mount,
        nonce: nonce.clone(),
        outcome: ReceiptOutcome::Done,
        mount: None,
        failed_step: None,
        errno: None,
        said: None,
        boot: String::from("0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5b"),
        time: String::from("2026-12-26T00:00:00-05:00"),
    };
    let folder: ReceiptsFolder = ReceiptsFolder::at(results, unsafe { libc::getuid() });
    let publishing: ReceiptsFolder = folder.clone();
    let answer: CloneMountReceipt = receipt.clone();
    let publisher = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        publishing
            .publish(&answer)
            .expect("the late receipt is filed");
    });
    let look: ReceiptLook = wait_for_the_receipt_with(
        &folder,
        dataset,
        nonce.as_str(),
        MountOperation::Mount,
        None,
        &probe,
        std::time::Duration::from_millis(100),
    );
    publisher.join().expect("the publisher ends");
    assert!(
        matches!(look, ReceiptLook::Answered(_)),
        "the late origin snapshot receipt is accepted while the pool writes slowly"
    );
}

/// The help marker is the one word the root half's help carries for this request.
#[test]
fn the_root_half_help_marker_is_recognised_in_a_help_text() {
    let help: String = String::from(
        "  origin-snapshot-mount-request listens for a clone's property and mounts its origin snapshot",
    );
    assert!(
        root_half_help_names_the_request(help.as_str()),
        "a root half whose help names the request is the one an add asks for a snapshot mount"
    );
    assert!(
        !root_half_help_names_the_request("usage: history_event-mount_git_worktree_clone_datasets"),
        "a root half whose help names no origin snapshot mount is the one the add must not wait for"
    );
}

/// A receipt of another operation or nonce is no answer yet;
/// only a fresh matching one answers.
#[test]
fn a_receipt_of_another_operation_is_no_answer_yet() {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
        CloneMountReceipt,
        ReceiptOutcome,
    };
    let dataset: DatasetGuid = DatasetGuid::parse("9007199254740993").expect("guid");
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    let mount_receipt = CloneMountReceipt {
        dataset,
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse(nonce).expect("nonce"),
        outcome: ReceiptOutcome::Done,
        mount: None,
        failed_step: None,
        errno: None,
        said: None,
        boot: String::from("boot"),
        time: String::from("2026-12-26T00:00:00-05:00"),
    };
    let look: ReceiptLook = receipt_look_of(
        dataset,
        nonce,
        MountOperation::Unmount,
        Ok(Some(mount_receipt.clone())),
    );
    assert!(
        matches!(look, ReceiptLook::None),
        "the standing mount receipt is no answer to the unmount request yet"
    );
    let before: String = mount_receipt.text();
    assert!(
        matches!(
            fresh_answer(
                ReceiptLook::Answered(Box::new(mount_receipt.clone())),
                Some(before.as_str())
            ),
            ReceiptLook::None
        ),
        "a receipt unchanged since the request was written does not answer it"
    );
    let mut other = mount_receipt;
    other.time = String::from("2026-12-26T00:00:01-05:00");
    assert!(
        matches!(
            fresh_answer(
                ReceiptLook::Answered(Box::new(other)),
                Some(before.as_str())
            ),
            ReceiptLook::Answered(_)
        ),
        "a receipt that differs from the one before the request answers it"
    );
}

/// What:
///  The unmount builds its request through the one shared builder,
///  and the finish's way of asking it and the existing way call the same prepare and ask functions.
/// Why:
///  The unmount must reach the same root helper with the same proved fields whether it is asked in a settle or beside the finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(receipts).toContain('pub(super)fnrequest_of(');
/// expect(mount).not.toContain('fnrequest_of(');
/// expect(mount).toContain('fnprepare_origin_snapshot_unmount(');
/// expect(mount).toContain('fnask_the_prepared_unmount(');
/// ```
#[test]
fn the_unmount_uses_the_shared_request_builder_and_the_same_ask() {
    let mount: String = the_code_of_a_file(include_str!("add_route_origin_snapshot_mount.rs"));
    let receipts: String =
        the_code_of_a_file(include_str!("add_route_origin_snapshot_receipts.rs"));
    assert!(
        receipts.contains("pub(super)fnrequest_of("),
        "the request with its proofs is built in the receipts file shared by the mount and unmount asks"
    );
    assert!(
        !mount.contains("fnrequest_of("),
        "the mount file keeps no second request builder of its own"
    );
    assert!(
        mount.contains("fnprepare_origin_snapshot_unmount("),
        "the unmount request is prepared separately so a refusal stops the add before the repair starts"
    );
    assert!(
        mount.contains("fnask_the_prepared_unmount("),
        "the prepared unmount is asked through one function used by both the settle and the finish"
    );
    let unmount: usize = mount
        .find("pub(crate)fnunmount_the_origin_snapshot(")
        .expect("the settle's unmount wrapper stands");
    let prepare_call: usize = mount[unmount..]
        .find("prepare_origin_snapshot_unmount(")
        .expect("the settle's unmount wrapper prepares its request first");
    let ask_call: usize = mount[unmount..]
        .find("ask_the_prepared_unmount(")
        .expect("the settle's unmount wrapper asks the prepared request");
    assert!(
        prepare_call < ask_call,
        "the settle's unmount too prepares the request before asking the root helper"
    );
}

/// What:
///  One file's code alone,
///  its comment lines left out,
///  joined with no whitespace.
/// Why:
///  A control over where calls stand must not read doc comments or formatting whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeOnly = (text) => text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('').split(/\s+/).join('')
/// ```
fn the_code_of_a_file(text: &str) -> String {
    let mut code: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        code.push(line);
    }
    let joined: String = code.join("\n");
    let words: Vec<&str> = joined.split_whitespace().collect();
    return words.join("");
}
