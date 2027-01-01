//! Controls for the order of a landing:
//! the objects of the new commits can be read,
//! by real Git and by this program's own reader,
//! before the branch names them;
//! and a reader opened before the landing reads them after it.

use super::*;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::the_background_commit_helper::landing_commits::service_land::tests::{
    World,
    request,
    world,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::Path;
use std::sync::{
    Arc,
    Mutex,
};

/// Every object `tip` adds to what `base` reaches,
/// each read by real Git and by a reader opened now.
fn all_readable(
    repo: &Path,
    base: &str,
    tip: &str,
) -> usize {
    let listed: String = git_text(
        repo,
        &[
            "rev-list",
            "--objects",
            "--no-object-names",
            tip,
            "--not",
            base,
        ],
    );
    let database: ObjectDatabase =
        ObjectDatabase::open(repo.join(".git").as_path(), None, ObjectFormat::Sha1)
            .expect("reader");
    for name in listed.lines() {
        assert!(
            git_output(repo, &["cat-file", "-e", name]).status.success(),
            "Git lacks {name}"
        );
        let bytes: Vec<u8> = from_hex(name.as_bytes(), ObjectFormat::Sha1).expect("name");
        assert!(database.read(&bytes).is_some(), "the reader lacks {name}");
    }
    return listed.lines().count();
}

/// Lands one new file in a repository whose import keeps a pack when `as_a_pack`,
/// holding the landing where the objects exist and the branch has not moved,
/// and reads with a reader opened before the landing afterwards.
fn land_and_read_at_both_moments(
    name: &str,
    as_a_pack: bool,
) {
    let mut landing: World = world(name);
    let repo = landing.repo.clone();
    if as_a_pack {
        git(repo.as_path(), &["config", "fastimport.unpackLimit", "1"]);
    }
    let wanted = request(&landing, "mine", "folder/mine.txt", "mine\n");
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    // Opened before the landing, as an add's reader that was opened while the commit was being made.
    let earlier: ObjectDatabase =
        ObjectDatabase::open(repo.join(".git").as_path(), None, ObjectFormat::Sha1)
            .expect("reader");
    let held: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
    let (seen, watched, before) = (held.clone(), repo.clone(), base.clone());
    landing.context.on_objects_written = Some(Arc::new(move || {
        assert_eq!(
            git_text(watched.as_path(), &["rev-parse", "HEAD"]),
            before,
            "the branch has not moved"
        );
        let new: String = git_text(
            watched.as_path(),
            &["rev-parse", "refs/worktree/cli-git-service/1"],
        );
        let count: usize = all_readable(watched.as_path(), before.as_str(), new.as_str());
        seen.lock().expect("count").push(count);
    }));
    let outcomes = land_batch(&landing.context, 1, &[wanted]).expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    // The commit, its two trees and the blob (the blob was written by the request before the landing).
    assert_eq!(
        *held.lock().expect("count"),
        vec![4],
        "the held moment was looked at"
    );
    let tree: Vec<u8> = from_hex(
        git_text(repo.as_path(), &["rev-parse", "HEAD:folder"]).as_bytes(),
        ObjectFormat::Sha1,
    )
    .expect("name");
    assert!(
        earlier.read(&tree).is_some(),
        "the reader opened before the landing"
    );
    remove(landing.root.as_path());
}

/// Loose objects,
/// which Git's import makes of a small batch.
#[test]
fn the_objects_are_there_before_the_branch_moves() {
    land_and_read_at_both_moments("land-order-loose", false);
}

/// A kept pack,
/// which arrives after an earlier reader listed the packs.
#[test]
fn the_objects_of_a_kept_pack_are_there_before_the_branch_moves() {
    land_and_read_at_both_moments("land-order-pack", true);
}
