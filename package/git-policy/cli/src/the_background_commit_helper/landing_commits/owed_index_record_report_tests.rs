//! Controls for the lines `doctor` prints about the owed index records of one worktree:
//! which records are named,
//! what each line says about the index the record owes,
//! and that the report leaves every record as it found it.

use super::*;
use crate::the_background_commit_helper::landing_commits::owed_index_update::write;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::{
    Owed,
    directory_of,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// The branch every record here names.
const BRANCH: &str = "refs/heads/main";

/// The batch number every record here is filed under.
const BATCH: u64 = 7;

/// The branch value the record's landing started from.
const FROM: &str = "the value the branch held before the landing";

/// The commit the record's landing published.
const LANDED: &str = "the commit the landing published";

/// A record of an owed index update,
/// with the folder holding it given.
fn record_in(
    root: &Path,
    git_dir: &Path,
    seq: u64,
) -> Owed {
    return Owed {
        seq,
        repository: root.join("a-checkout-that-moved"),
        git_dir: git_dir.to_path_buf(),
        index: root
            .join("a-checkout-that-moved")
            .join(".git")
            .join("index"),
        reference: String::from(BRANCH),
        old: String::from(FROM),
        new: String::from(LANDED),
        paths: vec![b"one.txt".to_vec()],
        derived: false,
        merge_landing: true,
        corrections: Vec::new(),
    };
}

/// What a record's own file holds,
/// as bytes,
/// which a report must not change.
fn bytes_of(path: &Path) -> Vec<u8> {
    return std::fs::read(path).expect("the record is read as it stands");
}

/// What:
///  A record a checkout left before it moved is named by the report where it stands now,
///  with the batch,
///  the branch,
///  the commits and the file,
///  and it stays exactly as it was.
/// Why:
///  This is the shape the report is for:
///  the record was written under the Git directory of the checkout's earlier place,
///  and the checkout then stood elsewhere,
///  so no command of this worktree settles it and no command says it exists.
#[test]
fn a_record_a_checkout_left_before_it_moved_is_named_and_kept() {
    let root: PathBuf = fixture("owed-report-moved-checkout");
    let earlier: PathBuf = root.join("the-earlier-place").join(".git");
    let owed: Owed = record_in(root.as_path(), earlier.as_path(), BATCH);
    let written: PathBuf =
        write(&owed).expect("the record is written where the landing writes one");
    let now: PathBuf = root.join("where-the-checkout-stands-now").join(".git");
    std::fs::create_dir_all(directory_of(now.as_path())).expect("the owed folder of the new place");
    let path: PathBuf =
        directory_of(now.as_path()).join(written.file_name().expect("the record's own name"));
    std::fs::rename(written.as_path(), path.as_path())
        .expect("the checkout moved with its records");
    // The earlier place is gone with the move: nothing of it stands to be named as standing.
    std::fs::remove_dir_all(root.join("the-earlier-place")).expect("the earlier place is gone");
    let before: Vec<u8> = bytes_of(path.as_path());
    let lines: String = owed_index_record_lines(now.as_path());
    assert!(
        lines.contains(format!("batch {BATCH} still holds the index update of {BRANCH}").as_str()),
        "the batch and the branch are named: {lines}"
    );
    assert!(
        lines.contains(FROM) && lines.contains(LANDED),
        "the commits the landing stood between are named: {lines}"
    );
    assert!(
        lines.contains(
            format!(
                "its landing belongs to the checkout whose Git directory was {}",
                earlier.display()
            )
            .as_str()
        ),
        "the earlier place is named for what it was: {lines}"
    );
    assert!(
        lines.contains("that Git directory is not there any more"),
        "the report says the earlier place is gone, as it measured it: {lines}"
    );
    assert!(
        lines.contains(
            "so no index it names is installed here; this worktree's commit service settles the record when its index file is gone and the branch already holds that landing"
        ),
        "the report says which command settles it and when: {lines}"
    );
    assert!(
        lines.contains(path.display().to_string().as_str()),
        "the record's own file is named: {lines}"
    );
    assert!(
        lines.contains("removing it forgets which index entries that landing left"),
        "what removing it would forget is said: {lines}"
    );
    assert_eq!(
        bytes_of(path.as_path()),
        before,
        "the report changes nothing of the record"
    );
    remove(root.as_path());
}

/// A record of an earlier place whose Git directory still stands says so,
/// which tells a person with a clone of it left that the record's own checkout may still settle it.
#[test]
fn a_record_of_an_earlier_place_that_still_stands_says_so() {
    let root: PathBuf = fixture("owed-report-earlier-place-stands");
    let earlier: PathBuf = root.join("the-earlier-place").join(".git");
    let owed: Owed = record_in(root.as_path(), earlier.as_path(), BATCH);
    let written: PathBuf = write(&owed).expect("the record is written");
    let now: PathBuf = root.join("where-the-checkout-stands-now").join(".git");
    std::fs::create_dir_all(directory_of(now.as_path())).expect("the owed folder of the new place");
    let path: PathBuf =
        directory_of(now.as_path()).join(written.file_name().expect("the record's own name"));
    std::fs::rename(written.as_path(), path.as_path())
        .expect("the checkout moved with its records");
    let lines: String = owed_index_record_lines(now.as_path());
    assert!(
        lines.contains("that Git directory is still there"),
        "the earlier place is said to stand: {lines}"
    );
    assert!(
        path.exists(),
        "the report leaves the record where the checkout put it"
    );
    remove(root.as_path());
}

/// A record of this worktree's own index is said to be one a later command settles,
/// which is what tells a live obligation from a record nothing here can pay.
#[test]
fn a_record_of_this_worktrees_own_index_says_so() {
    let root: PathBuf = fixture("owed-report-own-index");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(directory_of(git_dir.as_path())).expect("the owed folder");
    std::fs::write(git_dir.join("index"), b"the index of this worktree")
        .expect("the index the record owes");
    let mut owed: Owed = record_in(root.as_path(), git_dir.as_path(), BATCH);
    owed.repository = root.clone();
    owed.index = git_dir.join("index");
    let path: PathBuf = write(&owed).expect("the record is written");
    let before: Vec<u8> = bytes_of(path.as_path());
    let lines: String = owed_index_record_lines(git_dir.as_path());
    assert!(
        lines.contains("the index it owes is this worktree's own"),
        "the record that can still be paid is told apart: {lines}"
    );
    assert_eq!(
        bytes_of(path.as_path()),
        before,
        "the report leaves the record as it stands"
    );
    remove(root.as_path());
}

/// A record of this worktree naming an index that is gone names the index it measured,
/// and says which command settles it and on what proof.
#[test]
fn a_record_of_this_worktree_whose_index_is_gone_names_the_index() {
    let root: PathBuf = fixture("owed-report-index-gone");
    let git_dir: PathBuf = root.join(".git");
    let owed: Owed = record_in(root.as_path(), git_dir.as_path(), BATCH);
    let path: PathBuf = write(&owed).expect("the record is written");
    let before: Vec<u8> = bytes_of(path.as_path());
    let lines: String = owed_index_record_lines(git_dir.as_path());
    assert!(
        lines.contains(
            format!(
                "the index it names, {}, is not there any more",
                owed.index.display()
            )
            .as_str()
        ),
        "the index and its absence are named: {lines}"
    );
    assert_eq!(
        bytes_of(path.as_path()),
        before,
        "the report changes nothing of the record"
    );
    remove(root.as_path());
}

/// A record of this worktree naming another index file that still stands says which command settles it,
/// and is not mistaken for one this worktree's own index settles.
#[test]
fn a_record_of_this_worktree_naming_another_index_file_says_so() {
    let root: PathBuf = fixture("owed-report-alternate-index");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(directory_of(git_dir.as_path())).expect("the owed folder");
    std::fs::write(
        root.join("other.index"),
        b"an index a command was told to use",
    )
    .expect("the alternate index");
    let mut owed: Owed = record_in(root.as_path(), git_dir.as_path(), BATCH);
    owed.index = root.join("other.index");
    let path: PathBuf = write(&owed).expect("the record is written");
    let before: Vec<u8> = bytes_of(path.as_path());
    let lines: String = owed_index_record_lines(git_dir.as_path());
    assert!(
        lines.contains(
            format!(
                "the index it names, {}, is not this worktree's default index",
                owed.index.display()
            )
            .as_str()
        ),
        "the alternate index is named and told apart: {lines}"
    );
    assert_eq!(
        bytes_of(path.as_path()),
        before,
        "the report leaves the record as it stands"
    );
    remove(root.as_path());
}

/// The remains of an obligation that ended are neither named nor removed:
/// nothing is owed there,
/// and a report changes nothing.
#[test]
fn the_remains_of_a_settled_obligation_are_neither_named_nor_removed() {
    let root: PathBuf = fixture("owed-report-settled-remains");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(directory_of(git_dir.as_path())).expect("the owed folder");
    let settled: PathBuf = directory_of(git_dir.as_path()).join(format!("{BATCH}.settled"));
    std::fs::write(settled.as_path(), b"").expect("the name a settlement leaves");
    let lines: String = owed_index_record_lines(git_dir.as_path());
    assert_eq!(lines, "", "nothing is owed and nothing is said");
    assert!(
        settled.exists(),
        "the report leaves the remains to the command that owns them"
    );
    remove(root.as_path());
}

/// A record that cannot be read is named with its file and kept:
/// a report that skipped it would say a worktree owes nothing when it cannot know that.
#[test]
fn a_record_that_cannot_be_read_is_named_and_kept() {
    let root: PathBuf = fixture("owed-report-unreadable");
    let git_dir: PathBuf = root.join(".git");
    let folder: PathBuf = directory_of(git_dir.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the owed folder");
    let path: PathBuf = folder.join(format!("{BATCH}.owed"));
    std::fs::write(path.as_path(), b"a record no build of this program writes")
        .expect("a record that holds none");
    let lines: String = owed_index_record_lines(git_dir.as_path());
    assert!(
        lines.contains(path.display().to_string().as_str()),
        "the file that cannot be read is named: {lines}"
    );
    assert!(
        lines.contains("holds none and is kept"),
        "the read's own words are given: {lines}"
    );
    assert!(path.exists(), "the record is kept");
    remove(root.as_path());
}

/// A worktree whose Git directory holds no record says nothing at all.
#[test]
fn a_worktree_that_owes_nothing_says_nothing() {
    let root: PathBuf = fixture("owed-report-nothing");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("a Git directory with no owed folder");
    assert_eq!(owed_index_record_lines(git_dir.as_path()), "");
    remove(root.as_path());
}
