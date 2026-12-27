//! Tests of reading the words of a checkout's sources.

/// Import the borrowed path types and the set of names.
use std::{
    collections::HashSet,
    path::PathBuf,
};

/// Import the deadline that bounds the scan.
use monochromatic_old_leftover_removal::deadline::Deadline;

/// Import the scan and the per-file readers.
use super::{
    collect_references,
    open_folder,
    read_text_of_reference_file,
};
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;

/// What:
/// `fn a_second() -> Deadline` is a deadline far enough away for one test scan.
/// Why:
/// The scan reads a handful of small files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aSecond = (): Deadline => Deadline.after(30_000);
/// ```
fn enough_time() -> Deadline {
    return Deadline::after(std::time::Duration::from_secs(30));
}

#[test]
fn a_source_file_that_is_not_utf8_still_names_its_image() {
    let root: tempfile::TempDir = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    std::fs::create_dir_all(&checkout).expect("checkout");
    let mut bytes: Vec<u8> = b"run = \"localhost/x:current\"\n".to_vec();
    bytes.extend([0xff_u8, 0xfe_u8, 0x00_u8]);
    std::fs::write(checkout.join("BUILD"), bytes).expect("BUILD");
    let words: HashSet<String> = collect_references(&checkout, &enough_time())
        .expect("a file with bytes that are not text must not make the checkout unreadable")
        .expect("the scan finished");
    assert!(words.contains("localhost/x:current"), "{words:?}");
}

#[test]
fn a_source_file_that_vanished_is_passed_over() {
    let root: tempfile::TempDir = scratch();
    let missing: PathBuf = root.path().join("gone.ts");
    assert_eq!(
        read_text_of_reference_file(&missing),
        Ok(None),
        "a file that is gone is no reason to keep everything"
    );
}

#[test]
fn a_source_file_that_cannot_be_read_another_way_stays_an_error() {
    let root: tempfile::TempDir = scratch();
    let folder: PathBuf = root.path().join("folder");
    std::fs::create_dir_all(&folder).expect("folder");
    assert!(
        read_text_of_reference_file(&folder).is_err(),
        "a folder where a file is expected is no vanished file"
    );
    let denied: PathBuf = root.path().join("denied.ts");
    std::fs::write(&denied, "localhost/y:current").expect("denied file");
    std::fs::set_permissions(&denied, std::os::unix::fs::PermissionsExt::from_mode(0o000))
        .expect("make the file unreadable");
    let result = read_text_of_reference_file(&denied);
    std::fs::set_permissions(&denied, std::os::unix::fs::PermissionsExt::from_mode(0o644))
        .expect("restore the file");
    assert!(result.is_err(), "an unreadable file keeps everything");
}

#[test]
fn a_checkout_folder_that_is_gone_is_an_error() {
    let root: tempfile::TempDir = scratch();
    let missing: PathBuf = root.path().join("gone-checkout");
    assert!(
        collect_references(&missing, &enough_time()).is_err(),
        "a checkout that is not there cannot be read and keeps every named image and volume"
    );
}

#[test]
fn a_folder_that_vanished_is_passed_over() {
    let root: tempfile::TempDir = scratch();
    let missing: PathBuf = root.path().join("gone");
    assert!(
        open_folder(&missing).is_ok_and(|found| return found.is_none()),
        "a folder that is gone is no reason to keep everything"
    );
}

#[test]
fn a_folder_that_cannot_be_read_another_way_stays_an_error() {
    let root: tempfile::TempDir = scratch();
    let file: PathBuf = root.path().join("plain");
    std::fs::write(&file, "x").expect("file");
    assert!(
        open_folder(&file).is_err(),
        "a plain file where a folder is expected is no vanished folder"
    );
    let denied: PathBuf = root.path().join("denied");
    std::fs::create_dir_all(&denied).expect("denied folder");
    std::fs::set_permissions(&denied, std::os::unix::fs::PermissionsExt::from_mode(0o000))
        .expect("make the folder unreadable");
    let result = open_folder(&denied);
    std::fs::set_permissions(&denied, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("restore the folder");
    assert!(result.is_err(), "an unreadable folder keeps everything");
}
