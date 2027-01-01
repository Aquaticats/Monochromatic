//! Controls for the cleanliness check against real Git 2.56.0 repositories:
//! a clean worktree is proven clean,
//! and each kind of difference (content,
//! mode,
//! type,
//! deletion,
//! staging,
//! untracked file,
//! operation in progress,
//! submodule,
//!  racy entry) is refused with its reason,
//! while an ignored file changes nothing;
//! an entry that recorded no nanoseconds is settled by content and never trusted.

use super::*;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::MOST_DIRECTORIES_HELD;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
    child_directory,
    started_this_test_in_a_child,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::{
    ONE_PLACE,
    PATIENCE,
    hold_the_only_place,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
    leave_free,
    open_descriptors,
    restore_limit,
    set_soft_limit,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::metadata_differs_from_entry;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk::tree_differs_from_index_beneath;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::ContentTarget;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::paths_whose_content_differs;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::tree_fields_by_content;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_held_paths::StatCursor;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_held_paths::stat_fields_beneath;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// A repository with two tracked files,
/// a tracked symbolic link and an ignored directory,
/// all older than the index.
fn aged_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("gitignore");
    std::fs::write(repo.join("a.txt"), b"alpha\n").expect("a");
    std::fs::create_dir(repo.join("dir")).expect("dir");
    std::fs::write(repo.join("dir/b.txt"), b"bravo\n").expect("b");
    std::os::unix::fs::symlink("a.txt", repo.join("link")).expect("link");
    for name in [".gitignore", "a.txt", "dir/b.txt", "link"] {
        age(repo.join(name).as_path());
    }
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    return repo;
}

/// The check for a main checkout,
/// whose Git directory is its `.git`.
fn check(repo: &Path) -> Result<CleanSource, CleanRefusal> {
    let git_dir: PathBuf = repo.join(".git");
    return check_clean(&git_context(), repo, git_dir.as_path(), git_dir.as_path());
}

/// The deepest of `depth` directories made below `root`,
/// the first named `top` and every one after it `d`.
///
/// Why:
/// one-character components keep the whole pathname below `PATH_MAX` at a depth no descriptor limit allows,
/// and the first name orders the index entries of two such trees.
fn deepest_of_nested_directories(
    root: &Path,
    top: &str,
    depth: usize,
) -> PathBuf {
    let mut deepest: PathBuf = root.join(top);
    std::fs::create_dir(deepest.as_path()).expect("the first directory of a nested tree");
    for _ in 1..depth {
        let next: PathBuf = deepest.join("d");
        std::fs::create_dir(next.as_path()).expect("a directory of a nested tree");
        deepest = next;
    }
    return deepest;
}

/// A tracked file one directory past the chain's bound is proven clean
/// with only the descriptors the walk itself needs,
/// in a child process of this test's own.
///
/// Why:
/// the room the walk is given is the count of the descriptors a process holds plus what filling the chain and the walk
///  past it need,
/// and a descriptor any thread opens between that count and the walk takes one of the room's places,
/// which left the walk one short in the container gate (issue 6478);
/// a child process runs one test and holds nothing of the process that started it,
/// so the count is the walk's own,
/// and the descriptor this test's own process holds across the whole walk reaches nothing the child measured.
/// The child takes its directory from `child_directory` rather than `fixture`,
/// so the watchdog no fixture arms never starts a thread there that opens descriptors while the room is measured.
/// The limit the child lowers belongs to that child alone,
/// so no other test of a threaded run opens under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the child: its own count, its own limit, its own walk
/// const before = setSoftLimit(openDescriptors() + room); const failures = theDeepWalkVerdict(root); setSoftLimit(before); expect(failures).toEqual([]);
/// // the parent: hold one descriptor, then start the child in a fixture of its own
/// const held = openFile('/dev/null'); startedThisTestInAChild(modulePath, name, fixture('clean-past-chain-bound'));
/// ```
#[test]
fn a_tracked_file_past_the_chain_bound_is_clean_at_the_walk_s_own_descriptor_room() {
    // What:     `child_directory` answers the fixture's path in the child the parent started, and nothing in the
    //           parent itself. `Option<PathBuf>` is "a path or nothing" (sibling: `PathBuf`, which cannot say "none").
    // Why:      the child's body is this same test function, so that answer is what tells the two apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = childDirectory(); // string | undefined
    // if (root !== undefined) { const failures = theDeepWalkVerdict(root); expect(failures).toEqual([]); return; }
    // ```
    let Some(root) = child_directory() else {
        // The descriptor this process holds until the child's walk has ended, which the child's count never sees.
        let _held: std::fs::File =
            std::fs::File::open("/dev/null").expect("a descriptor of this process");
        started_this_test_in_a_child(
            module_path!(),
            "a_tracked_file_past_the_chain_bound_is_clean_at_the_walk_s_own_descriptor_room",
            Some(fixture("clean-past-chain-bound").as_path()),
        );
        return;
    };
    let failures: Vec<String> = the_deep_walk_verdict(root.as_path());
    assert!(failures.is_empty(), "{failures:?}");
}

/// The sentences the child of the descriptor-room control failed with:
/// a worktree whose deepest tracked directory is one directory past the chain's bound is clean
/// when the walk has only the descriptors the chain and the walk need.
///
/// Why:
/// the child reports every check as one sentence and asserts them together,
/// so one failed check does not hide the ones after it,
/// and every sentence reaches the control that started it in the child's own panic text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeepWalkVerdict(root: string): string[]
/// ```
fn the_deep_walk_verdict(root: &Path) -> Vec<String> {
    // What:     `Vec::new()` is an empty growable array of `String`s that this function owns and hands back (siblings:
    //           `&str`/`&[String]`, which borrow, and `[String; N]`, whose length is fixed at compile time).
    // Why:      each failed check appends one sentence, and the helper writes them all as its verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures: Vec<String> = Vec::new();
    let repo: PathBuf = repository(root, "repo");
    // The tracked file at the bound and the one past it, so the walk fills the chain and then asks for the deeper
    //  parent.
    let at_bound: PathBuf =
        deepest_of_nested_directories(repo.as_path(), "a", MOST_DIRECTORIES_HELD);
    std::fs::write(at_bound.join("f"), b"at the bound\n").expect("the file at the bound");
    let past_bound: PathBuf =
        deepest_of_nested_directories(repo.as_path(), "b", MOST_DIRECTORIES_HELD + 1);
    std::fs::write(past_bound.join("f"), b"past the bound\n").expect("the file past the bound");
    for file in [at_bound.join("f"), past_bound.join("f")] {
        age(file.as_path());
    }
    git(repo.as_path(), &["add", "--all"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=deep paths"],
    );
    let git_dir: PathBuf = repo.join(".git");
    // A walk before the measured one, so whatever the reading of the index and the object database keeps open is open
    //  at the moment the limit is measured, and the room left is the walk's own.
    // What:     `if let Err(reason) = ...` takes the failure variant of a `Result` and names what it holds; the success
    //           variant goes unhandled here because this walk's answer is not the one under test.
    // Why:      a worktree that is not clean at the ordinary limit already says why, and the sentence goes into the
    //           verdict beside whatever the measured walk answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { walk(); } catch (reason) { failures.push(`the worktree is clean at the ordinary limit: ${reason}`); }
    // ```
    if let Err(reason) = check_clean_tracked(repo.as_path(), git_dir.as_path(), git_dir.as_path()) {
        failures.push(format!(
            "the worktree is clean at the ordinary limit: {reason}"
        ));
    }
    // The room the walk gets beyond what this process already holds: filling the chain takes one descriptor per kept
    //  directory, and the walk past the bound then needs two, its root's clone and the directory it is opening.
    //  The limit is this helper's own: it runs one test, so no other control's threads hold or open a descriptor here.
    let room: u64 = u64::try_from(MOST_DIRECTORIES_HELD + 1).expect("a count of descriptors");
    let before =
        set_soft_limit(u64::try_from(open_descriptors()).expect("a count of descriptors") + room);
    // The limit bounds descriptor numbers and not the count of open ones, so a gap an inherited table left below the
    //  count is a place the walk's next open still lands in: filling the gaps is what makes the room exactly `room`.
    let held: Vec<std::fs::File> =
        leave_free(usize::try_from(room).expect("a count of descriptors"));
    let verdict = check_clean_tracked(repo.as_path(), git_dir.as_path(), git_dir.as_path());
    drop(held);
    restore_limit(before);
    // The walk's answer: `Ok` carries what it proved, `Err` the sentence it refused with, and the guard reports a walk
    //  that answered with a count other than the two tracked files.
    match verdict {
        Ok(clean) if clean.tracked != 2 => failures.push(format!("both tracked files are proven, the one at the bound and the one past it: {}", clean.tracked)),
        Ok(_) => {}
        Err(reason) => failures.push(format!("a clean worktree whose deepest tracked directory is past the chain's bound: \"{reason}\"")),
    }
    return failures;
}

/// A clean,
/// aged worktree is clean and reports the commit and tree of `HEAD`.
#[test]
fn a_clean_worktree_is_clean_and_names_its_head() {
    let root: PathBuf = fixture("clean-ok");
    let repo: PathBuf = aged_repository(root.as_path());
    std::fs::create_dir(repo.join("ignored")).expect("ignored directory");
    std::fs::write(repo.join("ignored/cache"), b"cache\n").expect("ignored file");
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    assert_eq!(
        clean.head_commit,
        git_text(repo.as_path(), &["rev-parse", "HEAD"]).trim()
    );
    assert_eq!(
        to_hex_for_test(clean.head_tree.as_slice()),
        git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]).trim()
    );
    assert_eq!(clean.tracked, 4);
    remove(root.as_path());
}

/// The raw object name as hexadecimal.
fn to_hex_for_test(name: &[u8]) -> String {
    return name
        .iter()
        .map(|byte: &u8| {
            return format!("{byte:02x}");
        })
        .collect();
}

/// Each difference is refused,
/// and the reason names the path or the state.
#[test]
fn each_difference_is_refused_with_its_reason() {
    let root: PathBuf = fixture("clean-dirty");
    type Make = fn(&Path);
    let cases: [(&str, &str, CleanRefusalKind, Make); 11] = [
        (
            "rewritten content",
            "a.txt differs from its index entry",
            CleanRefusalKind::StatStale,
            |tree| {
                std::fs::write(tree.join("a.txt"), b"ALPHA\n").expect("write");
            },
        ),
        (
            "deleted",
            "dir/b.txt is missing",
            CleanRefusalKind::FileChanged,
            |tree| {
                std::fs::remove_file(tree.join("dir/b.txt")).expect("remove");
            },
        ),
        (
            "executable bit",
            "a.txt changed its executable bit",
            CleanRefusalKind::FileChanged,
            |tree| {
                std::fs::set_permissions(
                    tree.join("a.txt"),
                    std::os::unix::fs::PermissionsExt::from_mode(0o755),
                )
                .expect("chmod");
            },
        ),
        (
            "type change",
            "link changed its type",
            CleanRefusalKind::FileChanged,
            |tree| {
                std::fs::remove_file(tree.join("link")).expect("remove");
                std::fs::write(tree.join("link"), b"a.txt").expect("write");
            },
        ),
        (
            "untracked",
            "new.txt is untracked and not ignored",
            CleanRefusalKind::Untracked,
            |tree| {
                std::fs::write(tree.join("new.txt"), b"n").expect("write");
            },
        ),
        (
            "untracked in a directory",
            "dir/",
            CleanRefusalKind::Untracked,
            |tree| {
                std::fs::write(tree.join("dir/new.txt"), b"n").expect("write");
            },
        ),
        (
            "staged change",
            "a.txt is staged with a change",
            CleanRefusalKind::StagedChange,
            |tree| {
                std::fs::write(tree.join("a.txt"), b"staged\n").expect("write");
                git(tree, &["add", "a.txt"]);
            },
        ),
        (
            "staged deletion",
            "a.txt is staged as deleted",
            CleanRefusalKind::StagedChange,
            |tree| {
                git(tree, &["rm", "--quiet", "--cached", "a.txt"]);
            },
        ),
        (
            "merge in progress",
            "MERGE_HEAD exists",
            CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
            |tree| {
                let head: String = git_text(tree, &["rev-parse", "HEAD"]);
                std::fs::write(tree.join(".git/MERGE_HEAD"), head.as_bytes()).expect("write");
            },
        ),
        (
            "held index lock",
            "index.lock exists",
            CleanRefusalKind::OperationInProgress("index.lock"),
            |tree| {
                std::fs::write(tree.join(".git/index.lock"), b"").expect("write");
            },
        ),
        // The state `git bisect start` leaves when it is killed before it opens its log, which it writes after these two
        // (`BISECT_START`, then `BISECT_NAMES`, then `BISECT_LOG`; measured with Git 2.56 under `strace`).
        (
            "bisect killed before its log",
            "BISECT_START exists",
            CleanRefusalKind::OperationInProgress("BISECT_START"),
            |tree| {
                std::fs::write(tree.join(".git/BISECT_START"), b"feature\n").expect("write");
            },
        ),
    ];
    for (label, expected, kind, make) in cases {
        let one: PathBuf = repository(
            root.as_path(),
            format!("case-{}", label.replace(' ', "-")).as_str(),
        );
        std::fs::write(one.join(".gitignore"), b"ignored/\n").expect("gitignore");
        std::fs::write(one.join("a.txt"), b"alpha\n").expect("a");
        std::fs::create_dir(one.join("dir")).expect("dir");
        std::fs::write(one.join("dir/b.txt"), b"bravo\n").expect("b");
        std::os::unix::fs::symlink("a.txt", one.join("link")).expect("link");
        for name in [".gitignore", "a.txt", "dir/b.txt", "link"] {
            age(one.join(name).as_path());
        }
        git(one.as_path(), &["add", "--all"]);
        git(one.as_path(), &["commit", "--quiet", "--message=files"]);
        assert!(
            check(one.as_path()).is_ok(),
            "{label}: clean before the change"
        );
        make(one.as_path());
        let refusal: CleanRefusal = check(one.as_path()).expect_err(label);
        assert!(refusal.reason.contains(expected), "{label}: {refusal}");
        assert_eq!(
            refusal.kind, kind,
            "{label}: the kind is what the callers decide by"
        );
    }
    remove(root.as_path());
}

/// An entry whose recorded time is not earlier than the index file's own,
/// as Git reads a file written in the same second as the index,
/// proves nothing by its stat fields,
/// so it is refused.
/// The index is aged behind the entry it records,
/// so the entry is racy however long the two Git commands took.
#[test]
fn a_racy_entry_is_refused() {
    let root: PathBuf = fixture("clean-racy");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("fresh.txt"), b"fresh\n").expect("fresh");
    git(repo.as_path(), &["add", "fresh.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=fresh"]);
    age(repo.join(".git/index").as_path());
    let refusal: CleanRefusal = check(repo.as_path()).expect_err("racy");
    assert!(refusal.reason.contains("as new as the index"), "{refusal}");
    assert_eq!(refusal.kind, CleanRefusalKind::Racy);
    remove(root.as_path());
}

/// A submodule entry is refused:
/// its working directory would point at the source's module directory.
#[test]
fn a_submodule_entry_is_refused() {
    let root: PathBuf = fixture("clean-submodule");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            format!("160000,{},sub", head.trim()).as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    let refusal: CleanRefusal = check(repo.as_path()).expect_err("submodule");
    assert!(refusal.reason.contains("sub is a submodule"), "{refusal}");
    assert_eq!(refusal.kind, CleanRefusalKind::Submodule);
    remove(root.as_path());
}

/// A linked worktree is checked against its own Git directory and index.
#[test]
fn a_linked_worktree_is_checked_against_its_own_git_directory() {
    let root: PathBuf = fixture("clean-linked");
    let repo: PathBuf = aged_repository(root.as_path());
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "linked", "../linked"],
    );
    let linked: PathBuf = std::fs::canonicalize(root.join("linked")).expect("canonical");
    for name in ["a.txt", "dir/b.txt", ".gitignore", "link"] {
        age(linked.join(name).as_path());
    }
    git(linked.as_path(), &["update-index", "--refresh"]);
    let admin: PathBuf = repo.join(".git/worktrees/linked");
    // Git wrote the linked index within the second the files were aged, so refresh made it newer than the entries.
    let outcome: Result<CleanSource, CleanRefusal> = check_clean(
        &git_context(),
        linked.as_path(),
        admin.as_path(),
        repo.join(".git").as_path(),
    );
    assert!(outcome.is_ok(), "{outcome:?}");
    std::fs::write(linked.join("untracked.txt"), b"u").expect("write");
    assert!(
        check_clean(
            &git_context(),
            linked.as_path(),
            admin.as_path(),
            repo.join(".git").as_path()
        )
        .is_err()
    );
    remove(root.as_path());
}

/// The comparison below a held directory finds a tracked directory that was replaced by a link,
/// which a walk by path would follow to a copy;
/// with the real directories it agrees with the path comparison.
#[test]
fn the_comparison_below_a_handle_refuses_a_link_in_place_of_a_directory() {
    let root: PathBuf = fixture("clean-beneath");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let entries: Vec<StatEntry> =
        stored_stats(clean.index_bytes.as_slice(), clean.hash_length).expect("entries");
    let held: std::fs::File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(
        std::fs::canonicalize(repo.as_path())
            .expect("canonical")
            .as_path(),
    )
    .expect("handle");
    assert_eq!(
        tree_differs_from_index_beneath(&held, entries.as_slice(), clean.index_seconds),
        None,
        "positive control"
    );
    std::fs::create_dir(root.join("copy")).expect("copy");
    std::fs::copy(repo.join("dir/b.txt"), root.join("copy/b.txt")).expect("copy of the file");
    std::fs::rename(repo.join("dir"), root.join("dir.orig")).expect("moved away");
    std::os::unix::fs::symlink(root.join("copy"), repo.join("dir")).expect("link in its place");
    let reason: String =
        tree_differs_from_index_beneath(&held, entries.as_slice(), clean.index_seconds)
            .expect("refused");
    assert!(
        reason.contains("dir/b.txt") && reason.contains("link"),
        "{reason}"
    );
    remove(root.as_path());
}

/// A metadata that equals the entry is clean and one that does not names its path.
#[test]
fn metadata_of_a_file_in_hand_is_judged_like_its_path() {
    let root: PathBuf = fixture("clean-metadata");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let entries: Vec<StatEntry> =
        stored_stats(clean.index_bytes.as_slice(), clean.hash_length).expect("entries");
    let entry: &StatEntry = entries
        .iter()
        .find(|entry: &&StatEntry| {
            return entry.path == b"a.txt";
        })
        .expect("a.txt");
    let held = std::fs::File::open(repo.join("a.txt"))
        .expect("open")
        .metadata()
        .expect("metadata");
    assert_eq!(
        metadata_differs_from_entry(entry, &held, clean.index_seconds),
        None
    );
    std::fs::write(repo.join("a.txt"), b"ALPHA\n").expect("rewritten");
    let changed = std::fs::File::open(repo.join("a.txt"))
        .expect("open")
        .metadata()
        .expect("metadata");
    assert!(
        metadata_differs_from_entry(entry, &changed, clean.index_seconds)
            .expect("changed")
            .contains("a.txt")
    );
    remove(root.as_path());
}

/// Which kinds a reset can undo:
/// ordinary changes and a held `index.lock`,
/// and neither any other operation in progress nor an entry Git keeps outside the files.
#[test]
fn only_ordinary_changes_are_restorable() {
    let restorable = [
        CleanRefusalKind::StagedChange,
        CleanRefusalKind::FileChanged,
        CleanRefusalKind::ContentUnproven,
        CleanRefusalKind::StatStale,
        CleanRefusalKind::Racy,
        CleanRefusalKind::Untracked,
        CleanRefusalKind::OperationInProgress("index.lock"),
    ];
    let kept = [
        CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
        CleanRefusalKind::Unreadable,
        CleanRefusalKind::Unmerged,
        CleanRefusalKind::IntentToAdd,
        CleanRefusalKind::SkipWorktree,
        CleanRefusalKind::AssumeUnchanged,
        CleanRefusalKind::Submodule,
        CleanRefusalKind::NotPlain,
    ];
    assert!(restorable.iter().all(|kind: &CleanRefusalKind| {
        return kind.restorable();
    }));
    assert!(kept.iter().all(|kind: &CleanRefusalKind| {
        return !kind.restorable();
    }));
}

/// A staged change that comes first in the index does not hide a skip-worktree,
/// assume-unchanged or submodule entry that comes later,
/// and an operation in progress is never restorable;
/// an ordinary change is,
/// and so is a held `index.lock`,
/// whose whole index file the restore reads;
/// an ordinary change names `HEAD` with no index bytes.
#[test]
fn a_dirty_source_is_found_only_when_nothing_a_reset_cannot_undo_hides_in_it() {
    let root: PathBuf = fixture("clean-dirty-source");
    let repo: PathBuf = aged_repository(root.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let why = |tree: &Path| -> CleanRefusal {
        return check(tree).expect_err("not clean");
    };
    // A staged change on the first path in index order.
    std::fs::write(
        repo.join(".gitignore"),
        b"ignored/
staged
",
    )
    .expect("write");
    git(repo.as_path(), &["add", ".gitignore"]);
    let refusal: CleanRefusal = why(repo.as_path());
    assert_eq!(refusal.kind, CleanRefusalKind::StagedChange);
    let found: DirtySource = dirty_source(git_dir.as_path(), git_dir.as_path(), refusal.clone())
        .expect("an ordinary change");
    assert_eq!(
        found.source.head_commit,
        git_text(repo.as_path(), &["rev-parse", "HEAD"]).trim()
    );
    assert_eq!(
        found.source.index_bytes,
        std::fs::read(git_dir.join("index")).expect("index"),
        "the index as read, which proves nothing about the files"
    );
    assert_eq!(found.why, refusal);
    for (label, arguments, expected, kind) in [
        (
            "skip-worktree",
            vec!["update-index", "--skip-worktree", "dir/b.txt"],
            "skip-worktree",
            CleanRefusalKind::SkipWorktree,
        ),
        (
            "assume-unchanged",
            vec!["update-index", "--assume-unchanged", "a.txt"],
            "assume-unchanged",
            CleanRefusalKind::AssumeUnchanged,
        ),
    ] {
        git(repo.as_path(), arguments.as_slice());
        let hidden = dirty_source(git_dir.as_path(), git_dir.as_path(), why(repo.as_path()))
            .expect_err(label);
        assert_eq!(hidden.kind, kind, "{label}");
        assert!(hidden.reason.contains(expected), "{label}: {hidden}");
        git(
            repo.as_path(),
            &[
                "update-index",
                if label == "skip-worktree" {
                    "--no-skip-worktree"
                } else {
                    "--no-assume-unchanged"
                },
                if label == "skip-worktree" {
                    "dir/b.txt"
                } else {
                    "a.txt"
                },
            ],
        );
    }
    std::fs::write(
        repo.join(".git/MERGE_HEAD"),
        git_text(repo.as_path(), &["rev-parse", "HEAD"]).as_bytes(),
    )
    .expect("merge mark");
    let merging = why(repo.as_path());
    assert_eq!(
        dirty_source(git_dir.as_path(), git_dir.as_path(), merging.clone()),
        Err(merging),
        "an operation in progress stays a refusal"
    );
    std::fs::remove_file(repo.join(".git/MERGE_HEAD")).expect("merge mark goes");
    std::fs::write(repo.join(".git/index.lock"), b"").expect("lock");
    let locked = why(repo.as_path());
    assert_eq!(
        locked.kind,
        CleanRefusalKind::OperationInProgress("index.lock")
    );
    let held: DirtySource = dirty_source(git_dir.as_path(), git_dir.as_path(), locked)
        .expect("a held index.lock is restorable");
    assert_eq!(
        held.source.index_bytes,
        std::fs::read(git_dir.join("index")).expect("index"),
        "the whole index file is the source's to restore from"
    );
    remove(root.as_path());
}

/// The stat data and the parsed entries of the index `bytes`,
/// with the stat data the walk compares files with.
fn walk_inputs_of(
    bytes: &[u8]
) -> (
    Vec<StatEntry>,
    Vec<crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry>,
){
    let entries: Vec<StatEntry> = stored_stats(bytes, 20).expect("entries");
    let indexed: Vec<crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry> =
        crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index(
            bytes,
            crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1,
        )
        .expect("the index of the fixture is a plain one");
    return (entries, indexed);
}

/// The entries of a clean fixture and the index the walk compares them with.
fn walk_inputs(
    clean: &CleanSource
) -> (
    Vec<StatEntry>,
    Vec<crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry>,
){
    return walk_inputs_of(clean.index_bytes.as_slice());
}

/// The content decision's target for a fixture worktree,
/// whose Git directory is the one named.
fn content_target<'a>(
    worktree: &'a Path,
    git_dir: &'a Path,
    environment: &'a crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment,
) -> ContentTarget<'a> {
    return ContentTarget {
        root: worktree,
        git_dir,
        common_dir: git_dir,
        environment,
        format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1,
    };
}

/// One walk below the worktree root both judges every tracked file against its entry and returns the stat fields the snapshot's
///  index takes,
/// equal to what a lookup of each path alone returns,
/// so the files are looked at once.
#[test]
fn one_walk_judges_the_files_and_returns_their_stat_fields() {
    let root: PathBuf = fixture("clean-one-walk");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let (entries, indexed) = walk_inputs(&clean);
    let environment = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment();
    let canonical: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    let git_dir: PathBuf = canonical.join(".git");
    let fields: Vec<StatFields> = tree_fields_by_content(
        &content_target(canonical.as_path(), git_dir.as_path(), &environment),
        entries.as_slice(),
        indexed.as_slice(),
        clean.index_seconds,
    )
    .expect("every file agrees");
    let held: std::fs::File =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(canonical.as_path()).expect("handle");
    assert_eq!(fields.len(), entries.len());
    for (entry, found) in entries.iter().zip(&fields) {
        assert_eq!(
            Some(found.clone()),
            stat_fields_beneath(&held, entry.path.as_slice()),
            "{}",
            String::from_utf8_lossy(entry.path.as_slice())
        );
    }
    remove(root.as_path());
}

/// A file whose stat data cannot vouch for it,
/// and whose content still equals its committed blob,
/// is settled by content instead of refused,
/// and the walk returns its stat fields.
#[test]
fn one_walk_settles_a_stale_entry_by_content() {
    let root: PathBuf = fixture("clean-one-walk-stale");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let (entries, indexed) = walk_inputs(&clean);
    let environment = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment();
    let canonical: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    // The same bytes written again: the size and the content stand, the times the index recorded do not.
    std::fs::write(repo.join("a.txt"), b"alpha\n").expect("rewrite");
    let git_dir: PathBuf = canonical.join(".git");
    let fields: Vec<StatFields> = tree_fields_by_content(
        &content_target(canonical.as_path(), git_dir.as_path(), &environment),
        entries.as_slice(),
        indexed.as_slice(),
        clean.index_seconds,
    )
    .expect("the content settles the entry");
    assert_eq!(fields.len(), entries.len());
    remove(root.as_path());
}

/// The one walk refuses a changed file and names its path.
#[test]
fn the_one_walk_refuses_a_changed_file() {
    let root: PathBuf = fixture("clean-one-walk-changed");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let (entries, indexed) = walk_inputs(&clean);
    let environment = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment();
    let canonical: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    std::fs::write(repo.join("a.txt"), b"alpha, changed and longer\n").expect("change");
    let git_dir: PathBuf = canonical.join(".git");
    let changed: CleanRefusal = tree_fields_by_content(
        &content_target(canonical.as_path(), git_dir.as_path(), &environment),
        entries.as_slice(),
        indexed.as_slice(),
        clean.index_seconds,
    )
    .expect_err("a changed file");
    assert!(changed.reason.contains("a.txt"), "{}", changed.reason);
    assert_eq!(changed.kind, CleanRefusalKind::FileChanged);
    remove(root.as_path());
}

/// The one walk does not read through a link that stands where a directory was.
#[test]
fn the_one_walk_refuses_a_link_in_place_of_a_directory() {
    let root: PathBuf = fixture("clean-one-walk-link");
    let repo: PathBuf = aged_repository(root.as_path());
    let clean: CleanSource = check(repo.as_path()).expect("clean");
    let (entries, indexed) = walk_inputs(&clean);
    let environment = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment();
    let canonical: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    std::fs::create_dir(root.join("copy")).expect("copy");
    std::fs::copy(repo.join("dir/b.txt"), root.join("copy/b.txt")).expect("copy of the file");
    std::fs::rename(repo.join("dir"), root.join("dir.orig")).expect("moved away");
    std::os::unix::fs::symlink(root.join("copy"), repo.join("dir")).expect("link in its place");
    let git_dir: PathBuf = canonical.join(".git");
    let linked: CleanRefusal = tree_fields_by_content(
        &content_target(canonical.as_path(), git_dir.as_path(), &environment),
        entries.as_slice(),
        indexed.as_slice(),
        clean.index_seconds,
    )
    .expect_err("a link");
    assert!(linked.reason.contains("dir/b.txt"), "{}", linked.reason);
    remove(root.as_path());
}

/// A cursor keeps the directory it opened for the next path in it,
/// and opens another when the parent changes.
#[test]
fn the_cursor_answers_like_a_lookup_of_each_path_alone() {
    let root: PathBuf = fixture("clean-cursor");
    let repo: PathBuf = aged_repository(root.as_path());
    let held: std::fs::File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(
        std::fs::canonicalize(repo.as_path())
            .expect("canonical")
            .as_path(),
    )
    .expect("handle");
    let mut cursor: StatCursor<'_> = StatCursor::new(&held);
    for path in [
        "a.txt",
        "dir/b.txt",
        "a.txt",
        "link",
        "dir/b.txt",
        "dir/absent",
        "absent/dir/file",
    ] {
        assert_eq!(
            cursor.fields(path.as_bytes()),
            stat_fields_beneath(&held, path.as_bytes()),
            "{path}"
        );
    }
    remove(root.as_path());
}

/// What:
///  The tracked files are proven as a job of the process's blocking pool,
/// beside the untracked scan.
/// Why:
///   The proof walks every tracked file,
/// so a filesystem that stopped answering it would hold the scan's bounded wait
///  open if it ran on the task that awaits that scan;
/// a job of the pool is the only place it may run.
/// Only a job of the pool asks for a place of the process's bound on blocking jobs,
///  so an ask is the proof that the work left the calling thread:
/// the holder gives its place back on that ask and never on a clock.
///  The bound is the process's and is made once,
/// never resized
/// (`foundation/blocking_jobs_within_the_budget.rs`),
/// and so is the count of jobs waiting for a place,
/// so the body runs in a child process of its own
/// (`testing/process_wide_state_child_test_support.rs`):
/// in a threaded run another test has already made the bound with the CPUs' places,
/// and another test's job waiting for one answers this control's question (issue 6495).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (startedWithinAChildOfItsOwn(import.meta.url, 'the_tracked_files_are_proven_as_a_job_of_the_processs_blocking_pool')) return;
/// holdTheOnlyPlace(); expect(budgetedBlockingJobs()).toBe(1); expect(cleaned.isOk()).toBe(true); expect(asked).toBe(true);
/// ```
#[test]
fn the_tracked_files_are_proven_as_a_job_of_the_processs_blocking_pool() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_tracked_files_are_proven_as_a_job_of_the_processs_blocking_pool",
        || {
            let root: PathBuf = fixture("clean-a-place-of-the-bound");
            let repo: PathBuf = aged_repository(root.as_path());
            let (_given_back, finished) = hold_the_only_place();
            // What:     the number of places this child's bound on blocking jobs has, read before the work under test runs.
            // Why:      a process whose bound has more than one place cannot show that the work waited for one: the control
            //           holds one place of several, and the work under test takes another and starts at once.
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs(),
                ONE_PLACE,
                "this control is the first to ask for this child's places, so its bound is the one place it holds; in a process where another test's jobs asked first the bound keeps that process's number of places, and the work under test then starts at once"
            );
            let clean: Result<CleanSource, CleanRefusal> = check(repo.as_path());
            assert!(clean.is_ok(), "{:?}", clean.err());
            assert!(
                finished
                    .recv_timeout(PATIENCE)
                    .expect("the job that holds the only place never returned"),
                "the tracked files were proven without asking for a place of the process's bound on blocking jobs"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  Where the system refuses every thread,
/// the tracked files are still proven,
/// and the words of the refusal are the proof's own.
/// Why:
///   The owner's rule is "Commits should never fail.",
/// so a pool that cannot start a thread costs the check its overlap and never its answer.
///  The staged change is the tracked proof's refusal,
/// and a check that gave up on the pool would name the pool instead.
/// The body runs in a child process that is refused every thread it asks for.
#[test]
fn a_worktree_that_is_not_clean_is_still_refused_where_no_thread_can_start() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_worktree_that_is_not_clean_is_still_refused_where_no_thread_can_start",
        || {
            // The fixture's Git runs are processes of their own, so the limit is lifted while the repository is made and put back
            //  for the part this control measures.
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises");
            let root: PathBuf = fixture("clean-no-thread");
            let repo: PathBuf = aged_repository(root.as_path());
            std::fs::write(repo.join("a.txt"), b"edited\n").expect("edit");
            git(repo.as_path(), &["add", "a.txt"]);
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::refuse_threads_again()
                .expect("the process limit falls");
            let refused: Result<CleanSource, CleanRefusal> = check(repo.as_path());
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises again");
            let why: CleanRefusal = refused.expect_err("a staged change is not clean");
            assert!(
                why.reason.contains("a.txt is staged with a change"),
                "{}",
                why.reason
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  An entry that recorded no nanoseconds never proves which bytes its file holds,
/// and both content walks settle it by reading the file.
/// Why:
///   Zero is how a Git built without nanosecond support writes the counts it cannot express,
/// and the stat data comparison reads zero as "any value":
/// such an entry equals a file of the same length,
/// inode and second even after an edit of the same length,
/// so a walk that trusted it would certify bytes the committed blob does not name.
/// The walks exist to find exactly those files,
/// and the restore then writes the commit's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hideAnEdit(repo, 'a.txt', 'alpha\n', 'ALPHA\n'); zeroTheRecordedNanoseconds(entries);
/// expect(pathsWhoseContentDiffers(...)).toEqual(['a.txt']); expect(() => treeFieldsByContent(...)).toThrow(/a.txt/);
/// ```
#[test]
fn an_entry_that_recorded_no_nanoseconds_is_never_taken_as_proof_of_its_files_bytes() {
    let root: PathBuf = fixture("clean-zero-nanoseconds");
    let repo: PathBuf = aged_repository(root.as_path());
    assert!(
        check(repo.as_path()).is_ok(),
        "the fixture is clean before the edit"
    );
    assert!(
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::hide_an_edit(
            repo.as_path(),
            "a.txt",
            b"alpha\n",
            b"ALPHA\n"
        ),
        "the fixture hides its edit from Git's own check"
    );
    let index_path: PathBuf = repo.join(".git/index");
    let index_seconds: u32 = std::fs::metadata(index_path.as_path())
        .expect("the index is there")
        .mtime() as u32;
    let index_bytes: Vec<u8> =
        std::fs::read(index_path.as_path()).expect("the index the fixture carries");
    let (mut entries, indexed) = walk_inputs_of(index_bytes.as_slice());
    // An index written by a Git without nanosecond support records the same seconds, inode and size and zero for the counts
    //  it could not express, so the entry is what such a Git leaves for a file it recorded before the edit.
    for entry in &mut entries {
        entry.stored.ctime_nanos = 0;
        entry.stored.mtime_nanos = 0;
    }
    let environment = crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment();
    let canonical: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    let git_dir: PathBuf = canonical.join(".git");
    let target: ContentTarget<'_> =
        content_target(canonical.as_path(), git_dir.as_path(), &environment);
    let named: Vec<Vec<u8>> = paths_whose_content_differs(
        &target,
        entries.as_slice(),
        indexed.as_slice(),
        index_seconds,
    )
    .expect("the content walk runs");
    assert_eq!(
        named,
        vec![b"a.txt".to_vec()],
        "the edited bytes are named for removal"
    );
    let refused: CleanRefusal = tree_fields_by_content(
        &target,
        entries.as_slice(),
        indexed.as_slice(),
        index_seconds,
    )
    .expect_err("the walk refuses the edit rather than trusting the entry");
    assert!(refused.reason.contains("a.txt"), "{}", refused.reason);
    assert_eq!(refused.kind, CleanRefusalKind::FileChanged);
    remove(root.as_path());
}
