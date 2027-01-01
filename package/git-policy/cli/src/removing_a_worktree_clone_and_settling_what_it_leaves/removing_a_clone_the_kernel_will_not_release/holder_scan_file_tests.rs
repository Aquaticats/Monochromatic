//! Controls for the second root-owned file beside the receipt:
//!  a result written by the scan's own writer reads back and answers its request,
//!  a missing file is a refusal and never a clear answer,
//!  a result for another dataset or another nonce is refused by name,
//!  and a file another account owns or of another mode is refused before its bytes are read.

use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::*;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The GUID and the nonce a control's result answers.
fn a_request() -> (DatasetGuid, RequestNonce) {
    let dataset: DatasetGuid =
        DatasetGuid::parse("11709359031163289601").expect("a canonical GUID");
    let nonce: RequestNonce =
        RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("a nonce");
    return (dataset, nonce);
}

/// An empty scan under one request,
/// which is the result its own writer makes.
fn a_clear_scan(
    dataset: DatasetGuid,
    nonce: RequestNonce,
) -> HolderScan {
    return HolderScan {
        dataset,
        source: String::from("tank/one"),
        nonce,
        own_namespace: None,
        namespaces_scanned: 3,
        own_mounts: Vec::new(),
        holders: Vec::new(),
        incomplete: Vec::new(),
        time: String::from("2026-11-25T12:00:00-05:00"),
    };
}

/// A folder a control owns,
/// with the mode the design gives the results folder,
/// under the crate's own fixture root and removed by the control that made it.
fn a_folder(name: &str) -> (PathBuf, ScanFile) {
    let tree: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join(name);
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(&tree);
    std::fs::create_dir_all(&tree).expect("the fixture folder");
    std::fs::set_permissions(&tree, std::fs::Permissions::from_mode(0o755))
        .expect("the folder's mode");
    let scan_file: ScanFile = ScanFile::at(tree.clone(), libc_uid());
    return (tree, scan_file);
}

/// The account this control runs as,
/// which is the owner a fixture folder has.
fn libc_uid() -> u32 {
    // SAFETY: `getuid` takes no arguments and writes no memory.
    return unsafe { libc::getuid() };
}

/// A written result reads back,
/// answers the request it was written under,
/// and the file's name carries the GUID and the suffix.
#[test]
fn a_written_result_reads_back() {
    let (tree, scan_file) = a_folder("scan-file-reads");
    let (dataset, nonce) = a_request();
    let scan: HolderScan = a_clear_scan(dataset, nonce.clone());
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    std::fs::write(&path, scan.text()).expect("the result is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("the file's mode");
    assert_eq!(
        scan_file.entry_name(dataset),
        format!("{}.holder-scan", dataset.file_name())
    );
    let read: HolderScan = scan_file
        .read_the_scan_file(dataset, &nonce)
        .expect("the result reads");
    assert_eq!(read, scan);
    assert!(read.is_clear());
}

/// A missing file is a refusal,
/// so a receipt beside it is never read as a clear scan.
#[test]
fn a_missing_file_is_a_refusal() {
    let (tree, scan_file) = a_folder("scan-file-missing");
    let (dataset, nonce) = a_request();
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    match scan_file.read_the_scan_file(dataset, &nonce) {
        Err(ScanFileRefusal::Absent {
            path: found,
        }) => assert_eq!(found, path),
        other => panic!("a missing file is a refusal, not {other:?}"),
    }
}

/// A result for another request of the same dataset,
/// and one for another dataset,
/// are refused by name.
#[test]
fn a_result_for_another_request_is_stale() {
    let (tree, scan_file) = a_folder("scan-file-stale");
    let (dataset, nonce) = a_request();
    let scan: HolderScan = a_clear_scan(dataset, nonce.clone());
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    std::fs::write(&path, scan.text()).expect("the result is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("the file's mode");
    let other: RequestNonce =
        RequestNonce::parse("fedcba9876543210fedcba9876543210").expect("a nonce");
    assert!(matches!(
        scan_file.read_the_scan_file(dataset, &other),
        Err(ScanFileRefusal::Stale { .. })
    ));
    let elsewhere: DatasetGuid = DatasetGuid::parse("11709359031163289602").expect("a GUID");
    assert!(matches!(
        scan_file.read_the_scan_file(elsewhere, &nonce),
        Err(ScanFileRefusal::Absent { .. })
    ));
}

/// What:
///  `doctor` reads the last scan for a clone with no request nonce or with its standing request's nonce,
///  and an older request's nonce is refused as older.
/// Why:
///  Doctor has no request of its own to match,
///  while a standing request makes another nonce an older file.
#[test]
fn the_last_request_reads_any_nonce_or_refuses_an_older_one() {
    let (tree, scan_file) = a_folder("scan-file-last-request");
    let (dataset, nonce) = a_request();
    let scan: HolderScan = a_clear_scan(dataset, nonce.clone());
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    std::fs::write(&path, scan.text()).expect("the result is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("the file's mode");
    let without_a_request: HolderScan = scan_file
        .read_the_scan_file_for_last_request(dataset, None)
        .expect("doctor reads the last filed scan with no request nonce");
    assert_eq!(without_a_request, scan);
    let under_its_request: HolderScan = scan_file
        .read_the_scan_file_for_last_request(dataset, Some(&nonce))
        .expect("the file answers its own request");
    assert_eq!(under_its_request, scan);
    let other: RequestNonce =
        RequestNonce::parse("fedcba9876543210fedcba9876543210").expect("a nonce");
    let refusal = scan_file
        .read_the_scan_file_for_last_request(dataset, Some(&other))
        .expect_err("a file answering another request is older");
    assert!(matches!(refusal, ScanFileRefusal::Stale { .. }));
    let words: String = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal(&refusal);
    assert!(
        words.contains("is older than the request at hand"),
        "{words}"
    );
    assert!(!words.contains("no holder"), "{words}");
}

/// What:
///  An absent file and an unreadable file are said as absent and unreadable,
///  never as a clear answer that no holder exists.
/// Why:
///  A person must look at the file or the account's permission rather than trust a clear holder list.
#[test]
fn a_missing_or_unreadable_file_is_said_as_that() {
    let (tree, scan_file) = a_folder("scan-file-words");
    let (dataset, nonce) = a_request();
    let absent: ScanFileRefusal = scan_file
        .read_the_scan_file(dataset, &nonce)
        .expect_err("a missing file is a refusal");
    let absent_words: String = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal(&absent);
    assert!(absent_words.contains("is absent"), "{absent_words}");
    assert!(!absent_words.contains("no holder"), "{absent_words}");
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    std::fs::write(&path, a_clear_scan(dataset, nonce.clone()).text())
        .expect("the result is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .expect("a mode the design does not give");
    let wrong_mode: ScanFileRefusal = scan_file
        .read_the_scan_file(dataset, &nonce)
        .expect_err("a wrong mode is a refusal");
    let mode_words: String = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal(&wrong_mode);
    assert!(mode_words.contains("is unreadable"), "{mode_words}");
    assert!(!mode_words.contains("no holder"), "{mode_words}");
}

/// A file of another mode,
/// and a text that is not a result,
/// are refused before anything in it is used.
#[test]
fn a_wrong_mode_or_a_foreign_text_is_refused() {
    let (tree, scan_file) = a_folder("scan-file-modes");
    let (dataset, nonce) = a_request();
    let path: PathBuf = tree.join(scan_file.entry_name(dataset));
    std::fs::write(&path, a_clear_scan(dataset, nonce.clone()).text())
        .expect("the result is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .expect("a mode the design does not give");
    assert!(matches!(
        scan_file.read_the_scan_file(dataset, &nonce),
        Err(ScanFileRefusal::Mode { .. })
    ));
    std::fs::write(&path, "not a scan result\n").expect("a foreign text is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("the file's mode");
    assert!(matches!(
        scan_file.read_the_scan_file(dataset, &nonce),
        Err(ScanFileRefusal::NotAResult { .. })
    ));
    // A folder that is not there at all is a folder refusal and not an absent file.
    let gone: PathBuf = tree.join("no-such-folder");
    let elsewhere: ScanFile = ScanFile::at(gone, libc_uid());
    assert!(matches!(
        elsewhere.read_the_scan_file(dataset, &nonce),
        Err(ScanFileRefusal::Folder { .. })
    ));
}
