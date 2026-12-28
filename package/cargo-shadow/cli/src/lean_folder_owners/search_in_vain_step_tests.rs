//! What:
//! The controls of when the search of the checkouts is made again:
//! a new unnamed folder or checkout starts one in the same pass,
//! the remembered time runs out,
//! a cut record starts one,
//! and the record is pruned and written only when it changed.
//! Why:
//! A remembered search is only a saving of work while what it depended on still holds,
//! and it must never shorten the life of an unnamed folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a search made again', () => { /* ... */ })
//! ```

/// The remembered search and the questions it answers.
use super::search_in_vain;
/// The fixture and helpers of the read cost control.
use super::search_in_vain_tests::{
    Fixture,
    add_worktree,
    cargo_tree,
    fixture,
    learn_at,
    loose_tree,
};
/// The step under test,
/// its request and the listing of the base.
use crate::lean_build_folders::BackgroundRemovals;
use crate::lean_build_trees::list_trees;
/// The wall clock of the pass.
use crate::lean_identity::now_seconds;
use crate::lean_run::{
    Mechanism,
    RunOptions,
};
/// The production entry of the step.
use crate::lean_run_folders::folder_report;
/// Fixtures of the lean tests.
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    real_environment,
};
/// Files and paths.
use std::{
    fs,
    path::PathBuf,
    time::Duration,
};

#[test]
fn a_new_unnamed_folder_is_found_in_the_same_pass() {
    let fixture: Fixture = fixture();
    let _loose: PathBuf = loose_tree(&fixture);
    let now: i64 = 1_800_000_000;
    let _ = learn_at(&fixture, now);
    let manifest: PathBuf = fixture.repository.join("package/group/kept/Cargo.toml");
    let tree: PathBuf = cargo_tree(&fixture, &manifest);
    let (owners, _notes) = learn_at(&fixture, now);
    assert_eq!(
        owners.stands_with(&tree),
        Some(fixture.repository.as_path()),
        "the new unnamed folder was not looked for in the same pass"
    );
}

#[test]
fn a_new_checkout_starts_a_search() {
    let fixture: Fixture = fixture();
    let _loose: PathBuf = loose_tree(&fixture);
    let first_now: i64 = 1_800_000_000;
    let _ = learn_at(&fixture, first_now);
    let before = search_in_vain::read(Some(fixture.state.directory())).expect("remembered");
    assert_eq!(before.searched_at, first_now);
    let _worktree: PathBuf = add_worktree(&fixture, "new-checkout");
    let second_now: i64 = first_now + 1;
    let _ = learn_at(&fixture, second_now);
    let after = search_in_vain::read(Some(fixture.state.directory())).expect("remembered");
    assert_eq!(
        after.searched_at, second_now,
        "a new checkout did not start a search"
    );
}

#[test]
fn the_remembered_time_runs_out() {
    let fixture: Fixture = fixture();
    let manifest: PathBuf = fixture.repository.join("package/group/kept/Cargo.toml");
    let tree: PathBuf = cargo_tree(&fixture, &manifest);
    fs::remove_file(&manifest).expect("remove manifest");
    let now: i64 = 1_800_000_000;
    let (before, _before_notes) = learn_at(&fixture, now);
    assert!(
        before.stands_with(&tree).is_none(),
        "the folder was named while its manifest was absent"
    );
    fs::write(&manifest, "[workspace]\n").expect("restore manifest");
    let (recent, _recent_notes) = learn_at(&fixture, now + search_in_vain::RETRY_SECONDS - 1);
    assert!(
        recent.stands_with(&tree).is_none(),
        "the manifest that came back was looked for before the remembered time ran out"
    );
    let (expired, _expired_notes) = learn_at(&fixture, now + search_in_vain::RETRY_SECONDS);
    assert_eq!(
        expired.stands_with(&tree),
        Some(fixture.repository.as_path()),
        "the search was not made again after the remembered time ran out"
    );
}

#[test]
fn a_cut_record_means_a_search_and_no_error() {
    let fixture: Fixture = fixture();
    let manifest: PathBuf = fixture.repository.join("package/group/kept/Cargo.toml");
    let tree: PathBuf = cargo_tree(&fixture, &manifest);
    fs::remove_file(&manifest).expect("remove manifest");
    let now: i64 = 1_800_000_000;
    let _ = learn_at(&fixture, now);
    fs::write(&manifest, "[workspace]\n").expect("restore manifest");
    let record: PathBuf = fixture
        .state
        .directory()
        .join(search_in_vain::SEARCH_FILE_NAME);
    let whole: String = fs::read_to_string(&record).expect("the remembered record");
    let cut: &str = whole
        .strip_suffix('\n')
        .expect("the record ends with a newline");
    fs::write(&record, cut).expect("cut record");
    let (cut_owners, cut_notes) = learn_at(&fixture, now + 1);
    assert_eq!(
        cut_owners.stands_with(&tree),
        Some(fixture.repository.as_path()),
        "a cut record did not mean a new search"
    );
    assert!(
        cut_notes.is_empty(),
        "a cut record was reported as an error: {cut_notes:?}"
    );
    fs::remove_file(&manifest).expect("remove manifest again");
    let _ = learn_at(&fixture, now + 2);
    fs::write(&manifest, "[workspace]\n").expect("restore manifest again");
    fs::remove_file(&record).expect("remove record for the unreadable case");
    fs::create_dir(&record).expect("a directory at the record's name");
    let (unreadable_owners, unreadable_notes) = learn_at(&fixture, now + 3);
    assert_eq!(
        unreadable_owners.stands_with(&tree),
        Some(fixture.repository.as_path()),
        "an unreadable record did not mean a new search"
    );
    assert!(
        unreadable_notes.is_empty(),
        "an unreadable record was reported as an error: {unreadable_notes:?}"
    );
}

#[test]
fn the_record_is_pruned_and_written_only_when_changed() {
    let fixture: Fixture = fixture();
    let first_tree: PathBuf = loose_tree(&fixture);
    let second_workspace: PathBuf = fixture
        .repository
        .parent()
        .expect("top")
        .join("second-loose-workspace");
    fs::create_dir_all(&second_workspace).expect("workspace");
    let second_manifest: PathBuf = second_workspace.join("Cargo.toml");
    fs::write(&second_manifest, "[workspace]\n").expect("manifest");
    let second_tree: PathBuf = cargo_tree(&fixture, &second_manifest);
    let now: i64 = 1_800_000_000;
    let _ = learn_at(&fixture, now);
    let before = search_in_vain::read(Some(fixture.state.directory())).expect("remembered");
    assert!(before.unnamed.contains(&first_tree));
    assert!(before.unnamed.contains(&second_tree));
    fs::remove_dir_all(&second_tree).expect("remove second tree");
    let _ = learn_at(&fixture, now);
    let after = search_in_vain::read(Some(fixture.state.directory())).expect("remembered");
    assert!(after.unnamed.contains(&first_tree));
    assert!(
        !after.unnamed.contains(&second_tree),
        "the gone unnamed folder stayed in the remembered record"
    );
    let record: PathBuf = fixture
        .state
        .directory()
        .join(search_in_vain::SEARCH_FILE_NAME);
    let first_inode: u64 =
        std::os::unix::fs::MetadataExt::ino(&fs::metadata(&record).expect("record"));
    let _ = learn_at(&fixture, now);
    let second_inode: u64 =
        std::os::unix::fs::MetadataExt::ino(&fs::metadata(&record).expect("record"));
    assert_eq!(
        first_inode, second_inode,
        "an unchanged quiet pass rewrote the remembered record"
    );
}

#[test]
fn a_pass_over_the_step_keeps_a_young_unnamed_folder() {
    let fixture: Fixture = fixture();
    let _loose: PathBuf = loose_tree(&fixture);
    let now: i64 = now_seconds();
    let _ = learn_at(&fixture, now);
    let background: BackgroundRemovals = BackgroundRemovals::new();
    let options: RunOptions = RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline: Duration::from_secs(60),
        start: fixture.repository.clone(),
    };
    folder_report(
        &fixture.base,
        &options,
        &a_deadline_that_does_not_pass(),
        &real_environment(),
        &background,
        now,
        None,
    );
    background.finish();
    let trees = list_trees(&fixture.base, &a_deadline_that_does_not_pass()).expect("listing");
    assert_eq!(
        trees.len(),
        1,
        "a remembered search shortened the life of an unnamed young folder"
    );
}
