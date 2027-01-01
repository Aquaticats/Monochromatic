//! Controls for the proof attempt bound,
//!  its durable settle marker and its lines:
//!  the bound retries once and then falls back,
//!  the marker reads back for its own add and not for another,
//!  and the lines name the attempt,
//!  the reason and the route a person can follow.

use super::{
    PROOF_ATTEMPT_BOUND,
    SettleMarker,
    SettleNext,
    fallback_failed_line,
    fallback_route_line,
    fallback_started_line,
    kept_clone_started_line,
    next_after_proof_refusal,
    read_settle_marker,
    remove_settle_marker,
    retry_started_line,
    settle_refused_line,
    write_settle_marker,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// The slot every control of this file writes its marker for.
const SLOT: &str = "topic";

/// One fresh nonce.
fn a_nonce() -> RequestNonce {
    return RequestNonce::fresh().expect("the random source gives a nonce");
}

/// The proof refusal's own words.
fn a_refusal() -> String {
    return String::from(
        "plain.txt differs in its size: the clone holds 9, and the capture recorded 6",
    );
}

#[test]
fn the_bound_retries_once_and_then_falls_back() {
    assert_eq!(PROOF_ATTEMPT_BOUND, 2, "one retry after the first refusal");
    assert_eq!(
        next_after_proof_refusal(1, PROOF_ATTEMPT_BOUND),
        SettleNext::Retry,
        "the first refusal settles and proves again"
    );
    assert_eq!(
        next_after_proof_refusal(2, PROOF_ATTEMPT_BOUND),
        SettleNext::Fallback,
        "the last refusal falls back to Git's own checkout"
    );
}

#[test]
fn the_settle_marker_reads_back_for_its_own_add_only() {
    let home: PathBuf = fixture("proof-retry-marker");
    let nonce: RequestNonce = a_nonce();
    write_settle_marker(
        home.as_path(),
        SLOT,
        &nonce,
        SettleNext::Retry,
        1,
        a_refusal().as_str(),
        Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
    )
    .expect("the marker writes");
    let read: SettleMarker = read_settle_marker(home.as_path(), SLOT, &nonce)
        .expect("the marker reads")
        .expect("the marker is this add's");
    assert_eq!(
        read,
        SettleMarker {
            next: SettleNext::Retry,
            attempt: 1,
            reason: a_refusal(),
            tree: Some(String::from(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
            )),
        }
    );
    assert_eq!(
        read_settle_marker(home.as_path(), SLOT, &a_nonce()).expect("another add's look answers"),
        None,
        "another add's nonce makes the marker prove nothing"
    );
    remove_settle_marker(home.as_path(), SLOT).expect("the marker goes");
    assert_eq!(
        read_settle_marker(home.as_path(), SLOT, &nonce).expect("the absent marker answers"),
        None
    );
    remove(home.as_path());
}

#[test]
fn a_marker_reason_with_a_newline_stays_one_line() {
    let home: PathBuf = fixture("proof-retry-marker-line");
    let nonce: RequestNonce = a_nonce();
    write_settle_marker(
        home.as_path(),
        SLOT,
        &nonce,
        SettleNext::Fallback,
        2,
        "one line\nand a second",
        None,
    )
    .expect("the marker writes");
    let read: SettleMarker = read_settle_marker(home.as_path(), SLOT, &nonce)
        .expect("the marker reads")
        .expect("the marker is this add's");
    assert!(
        !read.reason.contains('\n'),
        "the marker keeps the reason on one line: {:?}",
        read.reason
    );
    assert!(read.reason.contains("and a second"), "{:?}", read.reason);
    remove(home.as_path());
}

#[test]
fn the_fill_word_marks_a_kept_clone_for_a_later_command() {
    assert_eq!(
        SettleNext::parse(SettleNext::Fill.word()),
        Some(SettleNext::Fill),
        "a kept clone's settle marker reads back as the fill"
    );
    assert_eq!(SettleNext::Fill.word(), "fill");
    let holders: [String; 2] = [
        String::from("process 41 (sleep)"),
        String::from("process 42 (git)"),
    ];
    let line: String = kept_clone_started_line(SLOT, holders.as_slice());
    assert!(line.contains(SLOT), "{line}");
    assert!(
        line.contains("is still held by process 41 (sleep) and process 42 (git), so"),
        "{line}"
    );
    assert!(line.contains("Git's own checkout"), "{line}");
    assert_eq!(
        line.lines().count(),
        1,
        "one line names the holders: {line}"
    );
    let nobody: String = kept_clone_started_line(SLOT, &[]);
    assert!(nobody.contains("is still held, so"), "{nobody}");
}

#[test]
fn the_lines_name_the_attempt_the_reason_and_the_route_that_finished() {
    let retry: String = retry_started_line(SLOT, 1, 2, PROOF_ATTEMPT_BOUND, a_refusal().as_str());
    assert!(retry.contains("attempt 1 of 2"), "{retry}");
    assert!(retry.contains("attempt 2 of 2"), "{retry}");
    assert!(retry.contains(a_refusal().as_str()), "{retry}");
    let started: String = fallback_started_line(SLOT, PROOF_ATTEMPT_BOUND, a_refusal().as_str());
    assert!(started.contains("all 2 attempts"), "{started}");
    assert!(started.contains("Git's own checkout"), "{started}");
    let after: String = String::from(
        "The worktree has the ignored files of the main checkout, including `node_modules` at the root and in every package; nothing more is needed for this worktree.",
    );
    let line: String = fallback_route_line(
        SLOT,
        PROOF_ATTEMPT_BOUND,
        a_refusal().as_str(),
        after.as_str(),
    );
    assert!(line.contains("Git's own checkout"), "{line}");
    assert!(line.contains(a_refusal().as_str()), "{line}");
    assert!(
        line.contains("ignored files") && line.contains("node_modules"),
        "{line}"
    );
    assert!(
        line.contains("nothing more is needed for this worktree"),
        "{line}"
    );
    assert!(
        !line.contains("nothing writing the main checkout"),
        "the unfollowable advice is gone: {line}"
    );
    let failed: String = fallback_failed_line(SLOT, "the clone could not be unmounted");
    assert!(
        failed.contains(&format!("run the add again at `{SLOT}`")),
        "{failed}"
    );
    assert!(failed.contains("continues this settle"), "{failed}");
    assert!(
        failed.contains(&format!("git worktree remove --force -- {SLOT}")),
        "the refusal names the removal that gets the slot out: {failed}"
    );
    let retry_refused: String = settle_refused_line(SLOT, "the clone could not be unmounted");
    assert!(
        retry_refused.contains(&format!("run the add again at `{SLOT}`")),
        "{retry_refused}"
    );
    assert!(
        retry_refused.contains(&format!("git worktree remove --force -- {SLOT}")),
        "{retry_refused}"
    );
}

/// What:
///  Each settle enters its named step before it scans for a holder and before it digests the tree,
///  and a held clone must take the same checked fill path as a resumed one.
/// Why:
///  The 2026-12-16 add spent 118.6 s between two steps inside `digest_of_the_tree`,
///  and then asked the handler for an unmount before reading the account's own mount tables.
///  A change that moves either call out of the step,
///  or drops the early held branch,
///  would put the long wait back in front of the person.
#[test]
fn each_settle_names_its_work_and_checks_this_account_before_asking_the_handler() {
    for (source, step) in [
        (include_str!("add_proof_settle.rs"), "zfsProofRetrySettle"),
        (include_str!("add_proof_fallback.rs"), "zfsProofFallback"),
    ] {
        let quoted: String = format!("begin_step(\"{step}\")");
        let entered: usize = source
            .find(quoted.as_str())
            .unwrap_or_else(|| panic!("{step} is entered by its settle"));
        let inside: &str = &source[entered..];
        let scan: usize = inside
            .find("a_verified_mounted_clone_is_held(steps, record)")
            .unwrap_or_else(|| panic!("{step} asks whether this account holds the clone"));
        let digest: usize = inside
            .find("settle_marker_tree(")
            .unwrap_or_else(|| panic!("{step} computes the settle marker's tree digest"));
        let held: usize = inside
            .find("if held_clone {")
            .unwrap_or_else(|| panic!("{step} handles a held clone before requesting unmount"));
        let checked_fill: usize = inside
            .find("keep_the_clone_and_finish_the_worktree(")
            .unwrap_or_else(|| panic!("{step} checks the original tree before the held fill"));
        let unmount: usize = inside
            .find("unmount_the_added_clone_if_nobody_wrote_into_it(steps, record)")
            .unwrap_or_else(|| panic!("{step} also handles an unheld clone"));
        assert!(
            scan < digest,
            "{step} asks about the holder before it digests the tree"
        );
        assert!(
            digest < held && held < checked_fill && checked_fill < unmount,
            "{step} checks every held tree before the fill or any request to unmount"
        );
        assert!(
            !inside.contains("if !fresh_marker {"),
            "{step} cannot exempt the first attempt from checking the recorded tree"
        );
    }
}
