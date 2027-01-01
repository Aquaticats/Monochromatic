//! Install-log checks:
//! exact line encoding,
//! reopening,
//! unfinished trailing appends and corruption.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::{
    take_directory_syncs,
    take_file_syncs,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// One created-entry record.
fn created(
    relative_path: &[u8],
    device: u64,
    inode: u64,
) -> InstalledPath {
    return InstalledPath {
        device,
        inode,
        relative_path: relative_path.to_vec(),
        selected: true,
    };
}

/// Intents and creations are appended as one JSON line each,
/// in the incumbent's spelling,
/// and read back on reopen.
#[test]
fn appended_records_are_read_back_on_reopen() {
    let root: PathBuf = fixture("install-log-round-trip");
    let stage: PathBuf = root.join(".cli-git-worktree-copy-x");
    std::fs::create_dir(stage.as_path()).expect("stage");
    {
        let mut opened: OpenedLog = open_install_log(stage.as_path()).expect("open");
        assert!(opened.recorded.intended.is_empty());
        assert!(opened.recorded.created.is_empty());
        opened
            .log
            .append_intents(&[b"a".to_vec(), b"b".to_vec()])
            .expect("intents");
        opened
            .log
            .append_creations(&[created(b"a", 1, 2)])
            .expect("creations");
        opened
            .log
            .append_intents(&[])
            .expect("empty intents write nothing");
    }
    let text: String = std::fs::read_to_string(stage.join(INSTALL_LOG_NAME)).expect("log");
    assert_eq!(
        text,
        "{\"intended\":[\"a\",\"b\"]}\n{\"created\":[{\"device\":\"1\",\"inode\":\"2\",\"relativePath\":\"a\",\"selected\":true}]}\n"
    );
    let reopened: OpenedLog = open_install_log(stage.as_path()).expect("reopen");
    assert_eq!(
        reopened.recorded.intended,
        vec![b"a".to_vec(), b"b".to_vec()]
    );
    assert_eq!(reopened.recorded.created, vec![created(b"a", 1, 2)]);
    remove(root.as_path());
}

/// What:
///  The install log is published whole and flushed by nobody,
///  its batches and the cut of an unfinished append alike.
/// Why:
///   A line names what the copy is about to create in a worktree Git has just made,
/// whose every byte the source still holds,
/// so a power cut costs the rollback of a partial installation and never a byte of a person's;
/// native Git flushes nothing for the worktree add it serves,
/// and a flush per batch is a commit of the whole btrfs filesystem on the add's waiting path
/// (`SPEC.md`,
/// "The records an add writes for itself").
/// The control that the recorders see a flush is a durable private file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openLog(); appendIntents(); appendCreations(); expect(fileSyncs()).toEqual([]);
/// ```
#[test]
fn the_install_log_flushes_nothing() {
    let root: PathBuf = fixture("install-log-flushes-nothing");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    take_file_syncs();
    take_directory_syncs();
    {
        let mut opened: OpenedLog = open_install_log(stage.as_path()).expect("open");
        opened
            .log
            .append_intents(&[b"a".to_vec()])
            .expect("intents");
        opened
            .log
            .append_creations(&[created(b"a", 1, 2)])
            .expect("creations");
    }
    assert_eq!(
        take_file_syncs(),
        Vec::<PathBuf>::new(),
        "the install log flushes no file"
    );
    assert_eq!(
        take_directory_syncs(),
        Vec::<PathBuf>::new(),
        "the install log flushes no directory"
    );
    let text: String = std::fs::read_to_string(stage.join(INSTALL_LOG_NAME)).expect("log");
    assert!(
        text.contains("\"intended\":[\"a\"]"),
        "the batch is published whole: {text}"
    );
    let control: PathBuf = root.join("durable-control");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file(control.as_path(), b"control")
        .expect("control");
    assert!(
        !take_file_syncs().is_empty(),
        "the recorder sees a durable private file"
    );
    remove(root.as_path());
}

/// The log's file is private.
#[cfg(unix)]
#[test]
fn log_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("install-log-private");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    let _opened: OpenedLog = open_install_log(stage.as_path()).expect("open");
    assert_eq!(
        std::fs::metadata(stage.join(INSTALL_LOG_NAME))
            .expect("log")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    remove(root.as_path());
}

/// An unfinished trailing append is ignored on reopen and cut from the file before new records follow it.
#[test]
fn unfinished_trailing_append_is_truncated() {
    let root: PathBuf = fixture("install-log-trailing");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    let complete: &str = "{\"intended\":[\"kept\"]}\n";
    write_private_file(
        stage.join(INSTALL_LOG_NAME).as_path(),
        format!("{complete}{{\"intended\":[\"half").as_bytes(),
    )
    .expect("log");
    let mut opened: OpenedLog = open_install_log(stage.as_path()).expect("reopen");
    assert_eq!(opened.recorded.intended, vec![b"kept".to_vec()]);
    opened
        .log
        .append_intents(&[b"next".to_vec()])
        .expect("append");
    drop(opened);
    assert_eq!(
        std::fs::read_to_string(stage.join(INSTALL_LOG_NAME)).expect("log"),
        format!("{complete}{{\"intended\":[\"next\"]}}\n")
    );
    remove(root.as_path());
}

/// A complete line that is not a record fails closed,
/// naming the log,
/// and the log is kept.
#[test]
fn corrupt_line_fails_closed() {
    let root: PathBuf = fixture("install-log-corrupt");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    let path: PathBuf = stage.join(INSTALL_LOG_NAME);
    write_private_file(path.as_path(), b"{\"other\":1}\n").expect("log");
    let failure: WorktreeCopyError = open_install_log(stage.as_path()).expect_err("corrupt");
    assert_eq!(
        failure.0,
        format!(
            "monochromatic-git-policy-cli: worktree-copy install log is corrupt: {}.",
            quote(path.to_string_lossy().as_ref())
        )
    );
    assert!(path.exists());
    remove(root.as_path());
}

/// A recorded intent with an unsafe path is refused as the incumbent refuses it.
#[test]
fn unsafe_intent_is_refused() {
    let root: PathBuf = fixture("install-log-unsafe");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    write_private_file(
        stage.join(INSTALL_LOG_NAME).as_path(),
        b"{\"intended\":[\"../up\"]}
",
    )
    .expect("log");
    let failure: WorktreeCopyError = open_install_log(stage.as_path()).expect_err("unsafe");
    assert_eq!(
        failure.0,
        "monochromatic-git-policy-cli: Git returned unsafe ignored path \"../up\"."
    );
    remove(root.as_path());
}

/// A complete line whose bytes are not text fails closed:
/// reading it with replacement characters would claim a path the writer never named.
#[test]
fn a_line_that_is_not_text_fails_closed() {
    let root: PathBuf = fixture("install-log-not-text");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    let path: PathBuf = stage.join(INSTALL_LOG_NAME);
    write_private_file(path.as_path(), b"{\"intended\":[\"cache/\xff\"]}\n").expect("log");
    let failure: WorktreeCopyError = open_install_log(stage.as_path()).expect_err("not text");
    assert_eq!(
        failure.0,
        format!(
            "monochromatic-git-policy-cli: worktree-copy install log is corrupt: {}.",
            quote(path.to_string_lossy().as_ref())
        )
    );
    assert!(path.exists(), "a log that cannot be read is kept");
    remove(root.as_path());
}

/// A batch that holds a name which is not text is written with the bytes of every name,
/// and read back with those bytes;
/// a batch of names that are text keeps the line an earlier release wrote and reads.
#[test]
fn a_batch_holding_a_name_that_is_not_text_round_trips_through_its_bytes() {
    let root: PathBuf = fixture("install-log-bytes");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    let awkward: Vec<u8> = b"cache/bad\xff.bin".to_vec();
    {
        let mut opened: OpenedLog = open_install_log(stage.as_path()).expect("open");
        opened
            .log
            .append_intents(&[b"cache".to_vec(), awkward.clone()])
            .expect("intents");
    }
    let text: String = std::fs::read_to_string(stage.join(INSTALL_LOG_NAME)).expect("log");
    assert_eq!(
        text, "{\"intendedHex\":[\"6361636865\",\"63616368652f626164ff2e62696e\"]}\n",
        "one name that is not text moves the whole batch to its bytes"
    );
    let reopened: OpenedLog = open_install_log(stage.as_path()).expect("reopen");
    assert_eq!(reopened.recorded.intended, vec![b"cache".to_vec(), awkward]);
    // A log the release before the bytes form wrote holds text only and is read as it is.
    let earlier: PathBuf = root.join("earlier");
    std::fs::create_dir(earlier.as_path()).expect("earlier stage");
    write_private_file(
        earlier.join(INSTALL_LOG_NAME).as_path(),
        b"{\"intended\":[\"cache\"]}\n{\"created\":[{\"device\":\"1\",\"inode\":\"2\",\"relativePath\":\"cache\",\"selected\":true}]}\n",
    )
    .expect("earlier log");
    let read_back: OpenedLog = open_install_log(earlier.as_path()).expect("earlier log is read");
    assert_eq!(read_back.recorded.intended, vec![b"cache".to_vec()]);
    assert_eq!(read_back.recorded.created, vec![created(b"cache", 1, 2)]);
    remove(root.as_path());
}
