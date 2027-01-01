//! Controls for the fill's private index:
//!  the normalized bytes keep every entry's facts,
//!  the private name is written whole,
//!  the publication is one rename,
//!  and every state a kill leaves is told apart.

use super::{
    index_for_the_fill,
    pending_stands,
    publish_the_private_index,
    published_stands,
    the_publication_ran,
    write_the_private_index,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use std::path::PathBuf;

/// A repository with two files and one commit.
fn a_repository(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(root.join("a.txt"), b"a\n").expect("the file");
    std::fs::write(root.join("b.txt"), b"b\n").expect("the file");
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    return root;
}

/// What:
///  A repository with two files and one commit,
///  and the registration Git's own `worktree add` made for a worktree of it called `topic`,
///  holding no index.
/// Why:
///  The fill writes into a registration Git made for the add,
///  and a registration Git made is one Git's own housekeeping keeps:
///  a directory made by hand is no worktree entry,
///  so the housekeeping `git commit` starts in the same repository prunes it,
///  `index.pending` with it.
///  The pruner ran 1.237 ms after a fixture's commit returned,
///  in one run of ten,
///  and failed this file's two controls beside other modules (issue 6518).
///  The words are the add's own:
///  `--no-checkout` leaves no index at the worktree's name,
///  and `--lock` is the lock the route takes for its registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, registration] = aRepositoryAndTheRegistrationGitMade('index-publication');
/// ```
fn a_repository_and_the_registration_git_made(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = a_repository(name);
    let checkout: PathBuf = root.join("topic");
    let checkout_text: String = checkout.display().to_string();
    let registration: PathBuf = root.join(".git").join("worktrees").join("topic");
    git(
        root.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "--lock",
            "--detach",
            checkout_text.as_str(),
            "main",
        ],
    );
    return (root, registration);
}

#[test]
fn the_fill_index_keeps_every_entry_and_its_facts() {
    let root: PathBuf = a_repository("index-normalized");
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let normalized: Vec<u8> =
        index_for_the_fill(index.as_slice(), 20).expect("the index is normalized");
    let before: Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry> =
        stored_stats(index.as_slice(), 20).expect("the entries");
    let after: Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry> =
        stored_stats(normalized.as_slice(), 20).expect("the entries");
    assert_eq!(before.len(), after.len());
    for (one, other) in before.iter().zip(after.iter()) {
        assert_eq!(one.path, other.path);
        assert_eq!(one.mode, other.mode);
        assert_eq!(
            one.stored, other.stored,
            "no stat field is taken from any file"
        );
    }
    let body: &[u8] = &normalized[..normalized.len() - 20];
    assert_eq!(
        &normalized[normalized.len() - 20..],
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(body).as_slice(),
        "the checksum is remade over the whole file"
    );
    remove(root.as_path());
}

#[test]
fn a_written_private_index_takes_the_worktrees_name_in_one_rename() {
    let (root, registration): (PathBuf, PathBuf) =
        a_repository_and_the_registration_git_made("index-publication");
    let admin: std::fs::File =
        std::fs::File::open(registration.as_path()).expect("the registration opens");
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let normalized: Vec<u8> =
        index_for_the_fill(index.as_slice(), 20).expect("the index is normalized");
    write_the_private_index(&admin, normalized.as_slice()).expect("the private write");
    assert!(pending_stands(registration.as_path()));
    assert!(
        !published_stands(registration.as_path()),
        "no index stands at the worktree's own name"
    );
    assert!(!the_publication_ran(registration.as_path()));
    publish_the_private_index(&admin, registration.as_path()).expect("the publication");
    assert!(!pending_stands(registration.as_path()));
    assert!(published_stands(registration.as_path()));
    assert!(the_publication_ran(registration.as_path()));
    assert_eq!(
        std::fs::read(registration.join("index")).expect("the published index"),
        normalized
    );
    remove(root.as_path());
}

#[test]
fn a_second_private_write_and_a_publication_over_a_name_refuse() {
    let (root, registration): (PathBuf, PathBuf) =
        a_repository_and_the_registration_git_made("index-refusals");
    let admin: std::fs::File =
        std::fs::File::open(registration.as_path()).expect("the registration opens");
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let normalized: Vec<u8> =
        index_for_the_fill(index.as_slice(), 20).expect("the index is normalized");
    write_the_private_index(&admin, normalized.as_slice()).expect("the first write");
    let second: String = write_the_private_index(&admin, normalized.as_slice())
        .expect_err("a second write replaces nothing");
    assert!(second.contains("cannot be made"), "{second}");
    std::fs::write(registration.join("index"), b"another command's index").expect("a name stands");
    let refused: String =
        publish_the_private_index(&admin, registration.as_path()).expect_err("the name is taken");
    assert!(
        refused.contains("cannot take the worktree's own name"),
        "{refused}"
    );
    assert!(
        pending_stands(registration.as_path()),
        "the private name still stands"
    );
    remove(root.as_path());
}

#[test]
fn an_index_that_is_no_index_refuses() {
    let refusal: String =
        index_for_the_fill(b"not an index", 20).expect_err("the bytes are no index");
    assert!(
        refusal.contains("cannot be written for the fill"),
        "{refusal}"
    );
    assert!(refusal.contains("Ways forward:"), "{refusal}");
}

/// What:
///  The repository's own housekeeping,
///  which `git commit` starts in the background,
///  leaves the private index standing and takes a registration made by hand beside it.
/// Why:
///   `git maintenance run --auto` runs `git worktree prune --expire 3.months.ago`,
///  and that removes a `worktrees/<name>` directory Git did not make,
///  taking `index.pending` with it:
///  the pruner ran 1.237 ms after a fixture's commit returned,
///  in one run of ten,
///  and failed this file's two controls beside other modules (issue 6518).
///  A registration Git made is an entry the prune keeps,
///  so this control refuses a fixture that goes back to a directory made by hand.
///  The hand-made registration beside it is the proof that the prune ran at all:
///  without it,
///  a standing registration would say nothing about a housekeeping that never reached this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, registration] = aRepositoryAndTheRegistrationGitMade('index-housekeeping');
/// writeThePrivateIndex(admin, normalized);
/// mkdirSync(join(root, '.git/worktrees/hand-made')); // no gitdir file, so no entry
/// git(root, ['maintenance', 'run', '--auto']);
/// git(root, ['worktree', 'prune', '--expire', '3.months.ago']);
/// expect(existsSync(join(root, '.git/worktrees/hand-made'))).toBe(false);
/// expect(pendingStands(registration)).toBe(true);
/// ```
#[test]
fn the_repositorys_own_housekeeping_leaves_the_private_index_standing() {
    let (root, registration): (PathBuf, PathBuf) =
        a_repository_and_the_registration_git_made("index-housekeeping");
    let admin: std::fs::File =
        std::fs::File::open(registration.as_path()).expect("the registration opens");
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let normalized: Vec<u8> =
        index_for_the_fill(index.as_slice(), 20).expect("the index is normalized");
    write_the_private_index(&admin, normalized.as_slice()).expect("the private write");
    let hand_made: PathBuf = root.join(".git").join("worktrees").join("hand-made");
    std::fs::create_dir_all(hand_made.as_path()).expect("the hand-made registration");
    std::fs::write(hand_made.join("index.pending"), b"x\n").expect("its private name");
    git(root.as_path(), &["maintenance", "run", "--auto"]);
    git(
        root.as_path(),
        &["worktree", "prune", "--expire", "3.months.ago"],
    );
    assert!(
        !hand_made.exists(),
        "the prune that ran here removes a registration Git did not make, so the standing \
         registration beside it says something"
    );
    assert!(
        pending_stands(registration.as_path()),
        "the housekeeping a commit starts prunes no registration Git made"
    );
    remove(root.as_path());
}
