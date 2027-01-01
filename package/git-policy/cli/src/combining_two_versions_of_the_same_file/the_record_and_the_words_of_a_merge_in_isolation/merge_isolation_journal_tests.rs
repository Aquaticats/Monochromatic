//! Controls for the isolated merge's intent record.

use super::*;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_conflict::{
    conflict_check_marker,
    conflict_check_matches,
    remember_conflict_check,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs;
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts as carry_parts;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// The intent every control uses.
fn intent(
    namespace: Option<&str>,
    target: Option<&str>,
) -> MergeIntent {
    return MergeIntent {
        owner: TransactionOwner {
            transaction_id: String::from("0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10"),
            owner_pid: 4242,
            owner_identity: String::from("linux:7"),
            created_at: String::from("2026-10-29T00:00:00.000Z"),
            owner_pid_namespace: namespace.map(String::from),
        },
        repository_root: PathBuf::from("/work/tree \"quoted\""),
        target_ref: target.map(String::from),
        old_oid: String::from("a".repeat(40)),
        new_oid: String::from("b".repeat(40)),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
}

/// A record reads back exactly,
/// with and without the optional fields.
#[test]
fn an_intent_round_trips() {
    for (namespace, target) in [
        (None, Some("refs/heads/main")),
        (Some("pid:[4026531836]"), Some("refs/heads/feature/x")),
        (None, None),
    ] {
        let original: MergeIntent = intent(namespace, target);
        let text: String = encode_merge_intent(&original);
        assert!(text.ends_with("}\n"));
        assert_eq!(parse_merge_intent(text.as_bytes()), Some(original));
    }
}

/// What:
///  A record keeps the bytes of the worktree root,
/// which is where recovery runs Git.
/// Why:
///   The merge is recovered in the worktree the merge was made in,
/// so a root that lost its bytes names a directory that does not exist,
/// and the recovery of a non-UTF-8 worktree fails.
#[test]
fn a_record_keeps_the_bytes_of_a_root_that_is_not_text() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let original: MergeIntent = MergeIntent {
        repository_root: PathBuf::from(OsStr::from_bytes(b"/work/tr\xffee")),
        ..intent(None, Some("refs/heads/main"))
    };
    let text: String = encode_merge_intent(&original);
    assert_eq!(parse_merge_intent(text.as_bytes()), Some(original));
}

/// What:
///  A record written by a release that spelled the root as plain text is still read,
/// and that text is the root.
/// Why:
///   A merge interrupted by an upgrade is recovered by the release that starts,
/// not dropped.
#[test]
fn a_record_of_a_plain_text_root_is_still_read() {
    let earlier: &str = "{\"schemaVersion\":1,\"state\":\"merge-intent\",\"transactionId\":\"0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10\",\"ownerPid\":4242,\"ownerIdentity\":\"linux:7\",\"createdAt\":\"2026-10-29T00:00:00.000Z\",\"repositoryRoot\":\"/work/tree\",\"targetRef\":\"refs/heads/main\",\"oldOid\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\"newOid\":\"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"}\n";
    let read: MergeIntent =
        parse_merge_intent(earlier.as_bytes()).expect("an earlier record still reads");
    assert_eq!(read.repository_root, PathBuf::from("/work/tree"));
}

/// A damaged record is not an intent.
#[test]
fn a_malformed_intent_is_refused() {
    let good: String = encode_merge_intent(&intent(None, Some("refs/heads/main")));
    // The bytes of the root the record holds beside its plain text.
    let bytes: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(Path::new("/work/tree \"quoted\""));
    for broken in [
        String::new(),
        String::from("[]"),
        String::from("not json"),
        // A version this build does not read: the one after the version it writes.
        good.replace(
            format!("\"schemaVersion\":{MERGE_INTENT_SCHEMA_VERSION}").as_str(),
            format!("\"schemaVersion\":{}", MERGE_INTENT_SCHEMA_VERSION + 1).as_str(),
        ),
        good.replace("merge-intent", "landing"),
        good.replace("\"ownerPid\":4242", "\"ownerPid\":0"),
        good.replace("\"ownerIdentity\":\"linux:7\"", "\"ownerIdentity\":\"\""),
        good.replace(&"a".repeat(40), ""),
        good.replace("\"newOid\"", "\"other\""),
        // The plain text alone is not the root: the reader takes the bytes, and those must name one.
        good.replace(bytes.as_str(), "z"),
    ] {
        assert_eq!(parse_merge_intent(broken.as_bytes()), None, "{broken}");
    }
    assert_eq!(parse_merge_intent(&[0xff, 0xfe]), None);
}

/// What:
///  A record that ended is removed without flushing its directory,
///  and a record the power loss brings back names a merge the branch already holds,
///  which recovery only loses again.
/// Why:
///  The flush after the removal was a third of the merge's fsyncs,
/// and it sits on the path the person waits for:
/// a merge that needs no resolution took 22 to 41 seconds in a measured disk stall where real Git took 9 to 16
///  milliseconds (finding 1 of the merge-and-pull audit of 2026-11-09).
///  It buys no safety:
/// a record that comes back after a power loss names a merge whose commit the branch already holds,
/// and `settle_failed_merge` drops it as already landed (`a_landed_merge_only_loses_its_record`),
/// or one whose branch moved,
///  which it settles the same way a later command always could.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMergeIntent(gitDir, intent); takeDirectorySyncs(); removeMergeIntent(path); expect(takeDirectorySyncs()).toEqual([]);
/// ```
#[test]
fn a_record_that_ended_is_removed_without_flushing_its_directory() {
    let root: PathBuf = fixture("merge-intent-removal-syncs");
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir(git_dir.as_path()).expect("git dir");
    let path: PathBuf =
        write_merge_intent(git_dir.as_path(), &intent(None, Some("refs/heads/main")))
            .expect("the record");
    // The write's own flushes are the price of "the record survives a crash before Git starts".
    let _written: Vec<PathBuf> = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs();
    take_file_syncs();
    remove_merge_intent(path.as_path()).expect("removed");
    assert!(!path.exists(), "the record is gone from the directory");
    let flushed: Vec<PathBuf> = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_directory_syncs();
    assert!(
        flushed.is_empty(),
        "the removal is not flushed: a record that comes back after a power loss is settled by the next command, so nothing waits on this flush: {flushed:?}"
    );
    remove(&root);
}

/// A record is written once,
/// listed,
/// and removed;
/// a second write of the same merge is refused.
#[test]
fn a_record_is_written_listed_and_removed() {
    let root: PathBuf = fixture("merge-intent-files");
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir(git_dir.as_path()).expect("git dir");
    assert_eq!(
        list_merge_intents(git_dir.as_path()).expect("absent directory"),
        Vec::<PathBuf>::new()
    );
    let first: MergeIntent = intent(None, Some("refs/heads/main"));
    let path: PathBuf = write_merge_intent(git_dir.as_path(), &first).expect("first write");
    assert_eq!(
        path,
        intent_path(git_dir.as_path(), first.owner.transaction_id.as_str())
    );
    assert_eq!(
        parse_merge_intent(std::fs::read(path.as_path()).expect("read").as_slice()),
        Some(first.clone())
    );
    assert!(
        write_merge_intent(git_dir.as_path(), &first).is_err(),
        "records are never rewritten"
    );
    let mut second: MergeIntent = intent(None, None);
    second.owner.transaction_id = String::from("11111111-6f5b-4d0e-9a55-3f5d8e2f6a10");
    let other: PathBuf = write_merge_intent(git_dir.as_path(), &second).expect("second write");
    std::fs::write(
        intent_directory(git_dir.as_path()).join("notes.txt"),
        b"not a record",
    )
    .expect("stray file");
    assert_eq!(
        list_merge_intents(git_dir.as_path()).expect("listing"),
        vec![path.clone(), other.clone()]
    );
    remove_merge_intent(path.as_path()).expect("remove");
    remove_merge_intent(path.as_path()).expect("removing twice is not an error");
    assert_eq!(
        list_merge_intents(git_dir.as_path()).expect("listing"),
        vec![other]
    );
    remove(&root);
}

/// What:
///  A record that carries the person's own work reads back byte for byte,
///  including a path that is not text.
/// Why:
///  A merge interrupted with the checkout cleared is finished from these bytes,
/// so a path that lost one byte would put the person's work at a name nothing reads.
#[test]
fn a_capture_round_trips() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let capture: Capture = Capture {
        commit: String::from("c".repeat(40)),
        reference: Some(String::from("refs/cli-git/carried/0b6c2c1e")),
        paths: vec![
            carry_parts::CapturedPath {
                path: b"dir/a b.txt".to_vec(),
                worktree: Some(carry_parts::CapturedFile {
                    mode: String::from("100755"),
                    raw: String::from("d".repeat(40)),
                    blob: String::from("e".repeat(40)),
                    permissions: Some(0o755),
                }),
                index: Some(carry_parts::CapturedIndex {
                    mode: String::from("100644"),
                    oid: String::from("f".repeat(40)),
                }),
            },
            carry_parts::CapturedPath {
                path: OsStr::from_bytes(b"not text \xff").as_bytes().to_vec(),
                worktree: None,
                index: Some(carry_parts::CapturedIndex {
                    mode: String::from("100644"),
                    oid: String::from("a".repeat(40)),
                }),
            },
        ],
    };
    let original: MergeIntent = MergeIntent {
        carried: Some(capture.clone()),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
        ..intent(None, Some("refs/heads/main"))
    };
    let text: String = encode_merge_intent(&original);
    assert_eq!(parse_merge_intent(text.as_bytes()), Some(original));
    assert!(
        text.contains("\"carried\""),
        "the record names the capture: {text}"
    );
}

/// What:
/// A record that is gone is never written again.
#[test]
fn a_gone_record_is_not_written_again() {
    let root: PathBuf = fixture("merge-intent-gone");
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir_all(git_dir.as_path()).expect("the git directory");
    let gone: MergeIntent = intent(None, Some("refs/heads/main"));
    let error: std::io::Error =
        replace_merge_intent(git_dir.as_path(), &gone).expect_err("writing a gone record fails");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(
        !intent_path(git_dir.as_path(), gone.owner.transaction_id.as_str()).exists(),
        "the gone record is not written back"
    );
    remove(root.as_path());
}

///  A record whose capture is damaged is refused,
///  rather than read as a merge with nothing carried.
/// Why:
///   Reading damage as absence would make the merge replace the person's paths with no copy of their bytes.
#[test]
fn a_damaged_capture_is_refused() {
    let capture: Capture = Capture {
        commit: String::from("c".repeat(40)),
        reference: Some(String::from("refs/cli-git/carried/0b6c2c1e")),
        paths: vec![carry_parts::CapturedPath {
            path: b"a.txt".to_vec(),
            worktree: Some(carry_parts::CapturedFile {
                mode: String::from("100644"),
                raw: String::from("d".repeat(40)),
                blob: String::from("e".repeat(40)),
                permissions: Some(0o600),
            }),
            index: None,
        }],
    };
    let text: String = encode_merge_intent(&MergeIntent {
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
        ..intent(None, Some("refs/heads/main"))
    });
    assert!(parse_merge_intent(text.as_bytes()).is_some());
    for broken in [
        text.replace("100644", ""),
        text.replace("\"raw\"", "\"other\""),
        text.replace("612e747874", ""),
        text.replace(
            "\"paths\":[",
            "\"paths\":[{\"index\":{\"mode\":\"100644\",\"oid\":\"ff\"}},",
        ),
    ] {
        assert_eq!(parse_merge_intent(broken.as_bytes()), None, "{broken}");
    }
}

/// What:
///  A parked merge's conflicted paths read back byte for byte,
///  and a record written before version 4 is still read with no conflict paths.
/// Why:
///  The listing and the line name the conflicted paths from the record,
///  and a merge interrupted before an upgrade keeps its record readable.
#[test]
fn a_parked_merges_conflict_paths_round_trip() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let original: MergeIntent = MergeIntent {
        typed_ref: Some(String::from("refs/heads/feature")),
        saved_behind_index_lock: false,
        side_ref: Some(String::from("refs/cli-git/kept/7")),
        conflict_paths: Some(vec![
            b"f.txt".to_vec(),
            OsStr::from_bytes(b"dir/not text \xff").as_bytes().to_vec(),
        ]),
        ..intent(None, Some("refs/heads/main"))
    };
    let text: String = encode_merge_intent(&original);
    assert!(text.contains("conflictPathsHex"), "{text}");
    assert_eq!(parse_merge_intent(text.as_bytes()), Some(original));
    for broken in [
        text.replace("\"conflictPathsHex\":\"", "\"conflictPathsHex\":\"z"),
        text.replace("\"conflictPathsHex\":\"", "\"conflictPathsHex\":\"662e7"),
    ] {
        assert_eq!(parse_merge_intent(broken.as_bytes()), None, "{broken}");
    }
    let earlier: &str = "{\"schemaVersion\":3,\"state\":\"merge-intent\",\"transactionId\":\"0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10\",\"ownerPid\":4242,\"ownerIdentity\":\"linux:7\",\"createdAt\":\"2026-10-29T00:00:00.000Z\",\"repositoryRoot\":\"/work/tree\",\"targetRef\":\"refs/heads/main\",\"oldOid\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\"newOid\":\"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\",\"typedRef\":\"refs/heads/feature\"}\n";
    let read: MergeIntent =
        parse_merge_intent(earlier.as_bytes()).expect("a version 3 record still reads");
    assert_eq!(read.conflict_paths, None);
    assert_eq!(read.typed_ref.as_deref(), Some("refs/heads/feature"));
}

/// What:
///  The marker beside a conflict record remembers the branch tip and the target head,
///  matches only those two,
///  and goes with the record.
/// Why:
///  A command whose branch and target did not move gets the same conflict answer without asking again,
///  and a marker that outlived its record would be read by nobody.
#[test]
fn a_conflict_check_marker_matches_only_its_two_oids_and_goes_with_the_record() {
    let root: PathBuf = fixture("merge-intent-conflict-check");
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir(git_dir.as_path()).expect("git dir");
    let record: PathBuf =
        write_merge_intent(git_dir.as_path(), &intent(None, Some("refs/heads/main")))
            .expect("the record");
    let typed: String = "c".repeat(40);
    let target: String = "d".repeat(40);
    assert!(!conflict_check_matches(
        record.as_path(),
        typed.as_str(),
        target.as_str()
    ));
    remember_conflict_check(record.as_path(), typed.as_str(), target.as_str());
    assert!(conflict_check_matches(
        record.as_path(),
        typed.as_str(),
        target.as_str()
    ));
    assert!(!conflict_check_matches(
        record.as_path(),
        "e".repeat(40).as_str(),
        target.as_str()
    ));
    assert!(!conflict_check_matches(
        record.as_path(),
        typed.as_str(),
        "e".repeat(40).as_str()
    ));
    remove_merge_intent(record.as_path()).expect("remove");
    assert!(!conflict_check_marker(record.as_path()).exists());
    remove(&root);
}

/// What:
///  This release's record keeps schema version 5 and names its writer's install marker as a field an older reader ignores.
/// Why:
///  0.6.1-alpha.148 reads schema versions 1 to 5 and ignores fields it does not know;
///  a record at version 6 is malformed to it and every command there refuses and advises removing the record,
///  which would lose a saved merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = encodeMergeIntent(intent); expect(text).toContain('"schemaVersion":5'); expect(text).toContain('"installMarker":true');
/// ```
#[test]
fn a_record_keeps_schema_version_five_and_says_it_leaves_the_install_marker() {
    let root: PathBuf = fixture("merge-intent-schema-five-install-marker");
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir(git_dir.as_path()).expect("git dir");
    let record: PathBuf =
        write_merge_intent(git_dir.as_path(), &intent(None, Some("refs/heads/main")))
            .expect("the record");
    let text: String = std::fs::read_to_string(record.as_path()).expect("the record text");
    assert!(text.contains("\"schemaVersion\":5"), "{text}");
    assert!(text.contains("\"installMarker\":true"), "{text}");
    assert!(
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::record_uses_install_marker(record.as_path()),
        "this release's record says its writer places the marker: {text}"
    );
    let earlier: String = text.replace(",\"installMarker\":true", "");
    assert_ne!(
        earlier, text,
        "the field is what says its writer places the marker"
    );
    std::fs::write(record.as_path(), earlier.as_bytes()).expect("the earlier record");
    assert!(
        !crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::record_uses_install_marker(record.as_path()),
        "a record of 0.6.1-alpha.148 has no such field and is judged as that release judged it"
    );
    assert!(
        parse_merge_intent(earlier.as_bytes()).is_some(),
        "the earlier record still reads"
    );
    remove_merge_intent(record.as_path()).expect("remove");
    remove(&root);
}
