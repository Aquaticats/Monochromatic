//! Controls for Git's own cleanliness reading at a slot:
//! a clean worktree,
//! one holding a modified tracked file,
//! and one holding an untracked file.
//! Why the three:
//!  Git's removal refuses both kinds of change with the same sentence and deletes a clean worktree without a force
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`),
//!  so each arm is a state a person meets.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One repository with one commit and one linked worktree of it,
///  whose registration is the one Git made.
/// Why:
///  The proof reads the registration's index and `HEAD`,
///  so a fixture that writes a registration by hand would prove something no worktree meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, worktree, registration] = aRepositoryAndItsWorktree('cleanliness');
/// ```
fn a_repository_and_its_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(repository.as_path(), &["init", "--quiet"]);
    std::fs::write(repository.join("a.txt"), b"one\n").expect("the tracked file writes");
    std::fs::write(repository.join("b.txt"), b"gone soon\n")
        .expect("the second tracked file writes");
    git(repository.as_path(), &["add", "a.txt", "b.txt"]);
    git(repository.as_path(), &["commit", "--quiet", "-m", "one"]);
    let worktree: PathBuf = root.join("worktree");
    git(
        repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().expect("the fixture path is text"),
        ],
    );
    let registration: PathBuf = repository.join(".git/worktrees/worktree");
    return (root, worktree, registration);
}

/// One reading of the three places a cleanliness check needs.
pub(super) fn the_places<'a>(
    slot: &'a Path,
    registration: &'a Path,
    common_dir: &'a Path,
) -> TheSlotToCheck<'a> {
    return TheSlotToCheck {
        slot,
        registration,
        common_dir,
    };
}

/// What:
///  Each change the arms put at a slot is refused by this reading and by stock
///  Git's own removal of a plain worktree of the same repository:
///  a staged modification,
///  a staged deletion,
///  a modified file,
///  and an untracked file.
/// Why:
///  The reading has to be Git's own rule,
///  and issue 6674 recorded the opposite
///  for the staged cases on a reading of Git's source that no release from `v2.35.0` to `v2.56.1` holds:
///  `check_clean_worktree` runs `git status --porcelain
///  --ignore-submodules=none` at the worktree (`builtin/worktree.c:1390` at Git `v2.56.1`),
///  and that listing holds a staged change.
///  So the premise is taken from a real invocation here,
///  beside the reading it decides,
///  and a future Git that deletes such a worktree fails this control before an
///  arm reports the wrapper as the one that changed its mind.
#[test]
fn each_change_gits_own_removal_refuses_is_not_clean() {
    for case in [
        "staged-modification",
        "staged-deletion",
        "modified",
        "untracked",
    ] {
        let (root, worktree, registration) = a_repository_and_its_worktree(case);
        let repository: PathBuf = root.join("repo");
        let common: PathBuf = repository.join(".git");
        // A plain worktree of the same repository, changed the same way: stock Git's own removal runs on that one,
        // because a clone at a slot is never handed to it.
        let plain: PathBuf = root.join("plain");
        git(
            repository.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        for changed in [&worktree, &plain] {
            let slot: PathBuf = changed.clone();
            match case {
                "staged-modification" => {
                    std::fs::write(slot.join("a.txt"), b"staged\n").expect("the edit writes");
                    git(slot.as_path(), &["add", "a.txt"]);
                }
                "staged-deletion" => {
                    git(slot.as_path(), &["rm", "--quiet", "b.txt"]);
                }
                "modified" => {
                    std::fs::write(slot.join("a.txt"), b"changed\n").expect("the edit writes");
                }
                _ => {
                    std::fs::write(slot.join("new.txt"), b"new\n").expect("the file writes");
                }
            }
        }
        let removed: std::process::Output = git_output(
            repository.as_path(),
            &[
                "worktree",
                "remove",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        assert_eq!(
            removed.status.code(),
            Some(128),
            "stock Git's own removal refuses a worktree with a {case}: {:?}",
            String::from_utf8_lossy(removed.stderr.as_slice())
        );
        let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
            git_context();
        let reading = TheLiveCleanliness {
            context: &context,
        };
        let refused: CleanRefusal = reading
            .the_slot_is_clean(&the_places(
                worktree.as_path(),
                registration.as_path(),
                common.as_path(),
            ))
            .expect_err("the reading refuses what Git's own removal refuses");
        let named: &str = match case {
            "staged-deletion" => "b.txt",
            "untracked" => "new.txt",
            _ => "a.txt",
        };
        assert!(
            refused.reason.contains(named),
            "the refusal names the change a person left ({case}): {refused}"
        );
        // Two plain worktrees hold the state, so the removal that refused one leaves the other for the fixture's own
        // cleanup, which needs the force it names.
        git(
            repository.as_path(),
            &[
                "worktree",
                "remove",
                "--force",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        remove(root.as_path());
    }
}

/// What:
///  A worktree Git would delete without a force is proved clean,
///  and one holding a modified tracked file or an untracked file is not.
/// Why:
///  The refusal is what stops a removal without force from destroying files a person never committed,
///  and a reading that answered clean for either change would take them.
#[test]
fn a_worktree_with_changes_is_not_clean() {
    let (root, worktree, registration) = a_repository_and_its_worktree("cleanliness-changes");
    let common: PathBuf = root.join("repo/.git");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let untouched = reading.the_slot_is_clean(&the_places(
        worktree.as_path(),
        registration.as_path(),
        common.as_path(),
    ));
    assert!(
        untouched.is_ok(),
        "a worktree Git added and nobody touched is clean: {untouched:?}"
    );
    std::fs::write(worktree.join("a.txt"), b"changed\n").expect("the edit writes");
    let modified: CleanRefusal = reading
        .the_slot_is_clean(&the_places(
            worktree.as_path(),
            registration.as_path(),
            common.as_path(),
        ))
        .expect_err("a modified tracked file is not clean");
    assert!(modified.reason.contains("a.txt"), "{modified}");
    assert_eq!(
        modified.kind,
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind::FileChanged
    );
    std::fs::write(worktree.join("a.txt"), b"one\n").expect("the file is put back");
    std::fs::write(worktree.join("new.txt"), b"untracked\n").expect("the untracked file writes");
    let untracked: CleanRefusal = reading
        .the_slot_is_clean(&the_places(
            worktree.as_path(),
            registration.as_path(),
            common.as_path(),
        ))
        .expect_err("an untracked file is not clean");
    assert!(untracked.reason.contains("new.txt"), "{untracked}");
    assert_eq!(
        untracked.kind,
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind::Untracked
    );
    remove(root.as_path());
}

/// What:
///  A worktree whose registration holds no index is proven clean when its files equal the tree of `HEAD`,
///  and a modified or untracked file still refuses it.
/// Why:
///  An add cut off before its index was published leaves checked-out files without an index,
///  which issue 7002's first handling refused as unreadable rather than proving the files.
#[test]
fn a_worktree_whose_index_is_absent_is_clean_only_when_its_files_match_head() {
    let (root, worktree, registration): (PathBuf, PathBuf, PathBuf) =
        a_repository_and_its_worktree("cleanliness-index-absent");
    let common: PathBuf = root.join("repo/.git");
    let context = git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let places = the_places(worktree.as_path(), registration.as_path(), common.as_path());
    std::fs::remove_file(registration.join("index").as_path())
        .expect("the index is taken away before it was published");
    reading
        .the_slot_is_clean(&places)
        .expect("an indexless worktree whose files match HEAD is clean");
    std::fs::write(worktree.join("a.txt"), b"changed\n").expect("the edit writes");
    let modified: CleanRefusal = reading
        .the_slot_is_clean(&places)
        .expect_err("a modified tracked file without an index is not clean");
    assert!(modified.reason.contains("a.txt"), "{modified}");
    assert_eq!(modified.kind, CleanRefusalKind::FileChanged, "{modified}");
    std::fs::write(worktree.join("a.txt"), b"one\n").expect("the file is put back");
    std::fs::write(worktree.join("new.txt"), b"untracked\n").expect("the untracked file writes");
    let untracked: CleanRefusal = reading
        .the_slot_is_clean(&places)
        .expect_err("an untracked file without an index is not clean");
    assert!(untracked.reason.contains("new.txt"), "{untracked}");
    assert_eq!(untracked.kind, CleanRefusalKind::Untracked, "{untracked}");
    remove(root.as_path());
}

/// What:
///  A worktree whose registration holds no index is proven clean when its files equal a later commit on `main`,
///  and a change no commit a branch reaches holds is still refused and named.
/// Why:
///  An indexless clone of a later commit on a branch is the state a clone cut off before its index was published
///  leaves (issue 7002),
///  and the branch commit's tree is what proves the folder holds no work the repository lacks.
#[test]
fn a_worktree_whose_index_is_absent_is_clean_when_its_files_match_a_later_commit_on_main() {
    let (root, worktree, registration): (PathBuf, PathBuf, PathBuf) =
        a_repository_and_its_worktree("cleanliness-index-absent-later-main");
    let repository_path: PathBuf = root.join("repo");
    let common: PathBuf = repository_path.join(".git");
    std::fs::write(repository_path.join("a.txt"), b"later\n").expect("the edit writes");
    git(repository_path.as_path(), &["add", "--", "a.txt"]);
    git(
        repository_path.as_path(),
        &["commit", "--quiet", "-m", "later"],
    );
    std::fs::remove_file(registration.join("index").as_path())
        .expect("the index is taken away before it was published");
    std::fs::write(worktree.join("a.txt"), b"later\n").expect("the file writes");
    let context = git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let places = the_places(worktree.as_path(), registration.as_path(), common.as_path());
    reading
        .the_slot_is_clean(&places)
        .expect("an indexless worktree whose files match a later commit on main is clean");
    std::fs::write(worktree.join("a.txt"), b"uncommitted\n").expect("the edit writes");
    let modified: CleanRefusal = reading
        .the_slot_is_clean(&places)
        .expect_err("a change no commit holds is not clean");
    assert!(modified.reason.contains("a.txt"), "{modified}");
    assert_eq!(modified.kind, CleanRefusalKind::FileChanged, "{modified}");
    remove(root.as_path());
}

/// What:
///  A slot whose LFS path predates the index within one second is clean.
///  An equal timestamp and a replacement with the same size and mtime still need proof.
/// Why:
///  The live clone's image was written at nanosecond 883200 and its index at 230882559.
///  Comparing only seconds sent this file to the raw content check,
///  which cannot compare a filtered path.
///  Set both times explicitly so the result never depends on when the runner starts.
///  The attribute alone exercises the refusal without starting an external filter.
#[test]
fn a_fresh_filtered_file_older_than_its_index_is_clean_until_edited() {
    let (root, worktree, registration) = a_repository_and_its_worktree("cleanliness-filtered");
    let common: PathBuf = root.join("repo/.git");
    let image: PathBuf = worktree.join("picture.png");
    let index: PathBuf = registration.join("index");
    let instant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the system clock is after the epoch");
    let second = instant.as_secs() + 60;
    let written = std::time::UNIX_EPOCH + std::time::Duration::new(second, 883_200);
    let indexed = std::time::UNIX_EPOCH + std::time::Duration::new(second, 230_882_559);
    std::fs::write(
        worktree.join(".gitattributes"),
        b"*.png filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("the slot names the LFS filter");
    std::fs::write(&image, b"original").expect("the file writes");
    std::fs::File::open(&image)
        .expect("the image opens")
        .set_modified(written)
        .expect("the image receives the observed time");
    git(&worktree, &["add", ".gitattributes", "picture.png"]);
    git(
        &worktree,
        &["commit", "--quiet", "-m", "record the filtered path"],
    );
    let held = std::fs::File::open(&index).expect("the registration index opens");
    held.set_modified(indexed)
        .expect("the index follows the file");
    let context = git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let places = the_places(&worktree, &registration, &common);
    reading
        .the_slot_is_clean(&places)
        .expect("an exactly matching file older than the index is clean");
    held.set_modified(written).expect("the two times coincide");
    let refused = reading
        .the_slot_is_clean(&places)
        .expect_err("an equal timestamp cannot vouch for a filtered file");
    assert!(refused.reason.contains("filter=lfs"), "{refused}");
    let message = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence(
        "worktree",
        &refused,
    );
    assert!(message.contains("git -C worktree status"), "{message}");
    assert!(!message.contains("modified or untracked"), "{message}");
    assert!(!message.contains("discard"), "{message}");
    held.set_modified(indexed)
        .expect("the original index time returns");
    let replacement: PathBuf = worktree.join("replacement");
    std::fs::write(&replacement, b"modified").expect("a same-size edit");
    std::fs::File::open(&replacement)
        .expect("the replacement opens")
        .set_modified(written)
        .expect("the replacement has the original mtime");
    std::fs::rename(&replacement, &image).expect("the replacement occupies the same path");
    let changed = reading
        .the_slot_is_clean(&places)
        .expect_err("timestamp order cannot overrule a replacement");
    assert!(changed.reason.contains("picture.png"), "{changed}");
    assert_eq!(
        std::fs::read(&image).expect("the edit remains"),
        b"modified"
    );
    remove(root.as_path());
}

/// What:
///  The original index and the live checkout must agree on every field,
///  including the change time of a same-size edit that restored the modification time.
/// Why:
///  A replacement changes its inode.
///  An in-place write can change only ctime.
///  Compare fixed records so the test does not have to win a race with the clock.
#[test]
fn only_an_exact_record_outside_the_indexes_clock_tick_can_settle_the_second() {
    use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::proven_earlier_in_the_same_second;
    use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::{StatFields,StoredStat};
    let stored = StoredStat {
        ctime_seconds: 10,
        ctime_nanos: 2_000_000,
        mtime_seconds: 10,
        mtime_nanos: 1_000_000,
        ino: 37,
        uid: 1000,
        gid: 1000,
        size: 8,
    };
    let now = StatFields {
        ctime_seconds: stored.ctime_seconds,
        ctime_nanos: stored.ctime_nanos,
        mtime_seconds: stored.mtime_seconds,
        mtime_nanos: stored.mtime_nanos,
        dev: 2,
        ino: stored.ino,
        uid: stored.uid,
        gid: stored.gid,
        size: stored.size,
    };
    let tick = Some(1_000_000);
    let enough = (10, Some(3_000_000));
    assert!(proven_earlier_in_the_same_second(
        &now, &stored, enough, tick
    ));
    for fraction in [None, Some(0), Some(1_000_000), Some(2_999_999)] {
        assert!(!proven_earlier_in_the_same_second(
            &now,
            &stored,
            (10, fraction),
            tick
        ));
    }
    assert!(!proven_earlier_in_the_same_second(
        &now, &stored, enough, None
    ));
    let edited = StatFields {
        ctime_nanos: 2_000_001,
        ..now
    };
    assert!(!proven_earlier_in_the_same_second(
        &edited, &stored, enough, tick
    ));
    let smudged = StoredStat {
        size: 0,
        ..stored
    };
    assert!(!proven_earlier_in_the_same_second(
        &now, &smudged, enough, tick
    ));
    let coarse = StoredStat {
        mtime_nanos: 0,
        ..stored
    };
    let rounded = StatFields {
        mtime_nanos: 0,
        ..now
    };
    assert!(!proven_earlier_in_the_same_second(
        &rounded, &coarse, enough, tick
    ));
}

/// What:
///  One repository and linked worktree with a filtered file whose index entry holds `indexed`
/// and whose worktree copy holds `working`,
///  with its stat data stale.
/// Why:
///  The removal's content proof is asked on a real registration index,
///  and a stale entry is what makes it read the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slot = anLfsSlot('name', attributes, indexed, working);
/// ```
struct LfsSlot {
    /// The fixture folder removed when the control ends.
    root: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The linked worktree holding the filtered file.
    worktree: PathBuf,
    /// The registration directory Git made for the worktree.
    registration: PathBuf,
}

/// What:
///  The pointer text that names `content`.
/// Why:
///  It is the three lines Git LFS writes into the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerText(content: Buffer): string;
/// ```
fn pointer_text(content: &[u8]) -> String {
    return format!(
        "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize {}\n",
        hexadecimal_of_bytes(sha256(content).as_slice()),
        content.len()
    );
}

/// What:
///  Replace a worktree file with `bytes` and give it a time ahead of its index.
/// Why:
///  The stat proof must leave the file open for the content proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteStale(path: string, bytes: Buffer): void;
/// ```
fn rewrite_stale(
    path: &Path,
    bytes: &[u8],
) {
    std::fs::write(path, bytes).expect("the file writes");
    let ahead: std::time::SystemTime =
        std::time::SystemTime::now() + std::time::Duration::from_secs(120);
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file opens")
        .set_times(
            std::fs::FileTimes::new()
                .set_modified(ahead)
                .set_accessed(ahead),
        )
        .expect("the file time is set ahead");
}

/// What:
///  A repository with one filtered file at a linked worktree.
/// Why:
///  Each control states the index blob and the worktree bytes it wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anLfsSlot(name, attributes, indexed, working): LfsSlot;
/// ```
fn an_lfs_slot(
    name: &str,
    attributes: &str,
    indexed: &[u8],
    working: &[u8],
) -> LfsSlot {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(
        repository.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repository.join(".gitattributes"), attributes).expect("attributes");
    std::fs::write(repository.join("picture.png"), indexed).expect("the indexed file");
    git(
        repository.as_path(),
        &["add", ".gitattributes", "picture.png"],
    );
    git(
        repository.as_path(),
        &["commit", "--quiet", "--message=one"],
    );
    let worktree: PathBuf = root.join("worktree");
    git(
        repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().expect("the fixture path is text"),
        ],
    );
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    rewrite_stale(canonical.join("picture.png").as_path(), working);
    return LfsSlot {
        common: repository.join(".git"),
        registration: repository.join(".git/worktrees/worktree"),
        worktree: canonical,
        root,
    };
}

/// What:
///  The slot proof's answer for one filtered slot.
/// Why:
///  Every filtered control asks the same proof at the same seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = slotProof(slot);
/// ```
fn slot_proof(slot: &LfsSlot) -> Result<(), CleanRefusal> {
    let context = git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    return reading.the_slot_is_clean(&the_places(
        slot.worktree.as_path(),
        slot.registration.as_path(),
        slot.common.as_path(),
    ));
}

/// What:
///  A `filter=lfs` file whose stale entry hides content the pointer names is clean.
/// Why:
///  The removal must prove the bytes by the pointer's size and digest without running a filter.
#[test]
fn a_lfs_pointer_unchanged_with_stale_stat_data_is_clean() {
    let content: &[u8] = b"the image bytes\n";
    let pointer: String = pointer_text(content);
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-unchanged",
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
        pointer.as_bytes(),
        content,
    );
    slot_proof(&slot).expect("the pointer's size and digest prove the file unchanged");
    remove(slot.root.as_path());
}

/// What:
///  One changed byte of the same length is refused as an edit.
/// Why:
///  The size still fits the pointer,
///  so only the digest shows the change.
#[test]
fn a_lfs_file_with_one_changed_byte_of_the_same_size_is_refused() {
    let content: &[u8] = b"the image bytes\n";
    let pointer: String = pointer_text(content);
    let changed: &[u8] = b"the image bytez\n";
    assert_eq!(content.len(), changed.len());
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-one-byte",
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
        pointer.as_bytes(),
        changed,
    );
    let refused: CleanRefusal = slot_proof(&slot).expect_err("another digest is not clean");
    assert!(refused.reason.contains("picture.png"), "{refused}");
    assert_eq!(refused.kind, CleanRefusalKind::FileChanged, "{refused}");
    remove(slot.root.as_path());
}

/// What:
///  The unchanged content with another executable bit is refused.
/// Why:
///  A changed file mode is a change even when every byte agrees.
#[test]
fn a_lfs_file_with_same_bytes_and_another_mode_is_refused() {
    let content: &[u8] = b"the image bytes\n";
    let pointer: String = pointer_text(content);
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-mode",
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
        pointer.as_bytes(),
        content,
    );
    std::fs::set_permissions(
        slot.worktree.join("picture.png").as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the executable bit is set");
    let refused: CleanRefusal = slot_proof(&slot).expect_err("another mode is not clean");
    assert!(refused.reason.contains("executable bit"), "{refused}");
    assert_eq!(refused.kind, CleanRefusalKind::FileChanged, "{refused}");
    remove(slot.root.as_path());
}

/// What:
///  A file that still holds the pointer text itself is clean.
/// Why:
///  A never-downloaded checkout holds the index blob's own bytes.
#[test]
fn a_lfs_pointer_never_downloaded_is_clean() {
    let content: &[u8] = b"the image bytes\n";
    let pointer: String = pointer_text(content);
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-never-downloaded",
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
        pointer.as_bytes(),
        pointer.as_bytes(),
    );
    slot_proof(&slot).expect("the pointer text itself is the index blob's bytes");
    remove(slot.root.as_path());
}

/// What:
///  A broken pointer blob is refused as inconclusive.
/// Why:
///  Without a valid pointer neither size nor digest can be read from the index blob.
#[test]
fn a_lfs_broken_pointer_is_refused() {
    let broken: &[u8] = b"not an lfs pointer\n";
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-broken-pointer",
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
        broken,
        broken,
    );
    let refused: CleanRefusal = slot_proof(&slot).expect_err("a broken pointer proves nothing");
    assert!(refused.reason.contains("filter=lfs"), "{refused}");
    assert_eq!(refused.kind, CleanRefusalKind::ContentUnproven, "{refused}");
    remove(slot.root.as_path());
}

/// What:
///  Another filter is refused even when the bytes match its pointer.
/// Why:
///  Only `filter=lfs` has a proof that runs no filter.
#[test]
fn another_filter_is_refused() {
    let content: &[u8] = b"the image bytes\n";
    let pointer: String = pointer_text(content);
    let slot: LfsSlot = an_lfs_slot(
        "slots-lfs-other-filter",
        "*.png filter=other diff=other merge=other -text\n",
        pointer.as_bytes(),
        content,
    );
    let refused: CleanRefusal = slot_proof(&slot).expect_err("another filter proves nothing");
    assert!(refused.reason.contains("filter=other"), "{refused}");
    assert_eq!(refused.kind, CleanRefusalKind::ContentUnproven, "{refused}");
    remove(slot.root.as_path());
}
