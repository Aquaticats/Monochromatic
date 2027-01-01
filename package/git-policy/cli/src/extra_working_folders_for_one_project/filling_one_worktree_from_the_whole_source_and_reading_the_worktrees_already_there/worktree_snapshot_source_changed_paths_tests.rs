//! What:
//!  What the status of a worktree answers,
//!  and when the listing of untracked attributes files is asked for beside it.
//! Why:
//!  The `.gitattributes` listing is a `:(glob)` pattern the wrapper wrote,
//! so no pathspec mode the caller set may reach it:
//!  under literal mode it would match nothing and a modified attributes file would go unnoticed,
//! and two glob modes at once make Git refuse the listing and fail the restore.
//!  The listing is started only where the status names no attributes file and a wholly untracked folder may hold one,
//!  so each shape is judged both by the answer,
//!  which equals the one Git's listing gives,
//!  and by the Git processes it took.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect((await changedPaths(withGlobModes(), repo)).attributesChanged).toBe(true);
//! ```

use super::{
    ChangedPaths,
    changed_paths,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output;
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// An untracked `.gitattributes` file below the top is a change,
/// whatever glob modes the caller's environment sets.
#[test]
fn an_untracked_attributes_file_is_seen_under_the_callers_conflicting_glob_modes() {
    let root: PathBuf = fixture("changed-paths-glob-modes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("file.txt"), b"one\n").expect("write file.txt");
    git(repo.as_path(), &["add", "--", "file.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "file.txt"],
    );
    std::fs::create_dir(repo.join("sub")).expect("sub directory");
    std::fs::write(repo.join("sub/.gitattributes"), b"*.txt text\n")
        .expect("write sub/.gitattributes");
    let mut inherited = git_context();
    inherited
        .overlay
        .push((OsString::from("GIT_GLOB_PATHSPECS"), OsString::from("1")));
    inherited
        .overlay
        .push((OsString::from("GIT_NOGLOB_PATHSPECS"), OsString::from("1")));
    let changed: ChangedPaths = changed_paths(&inherited, repo.as_path())
        .expect("the listings answer despite the caller's modes");
    assert!(
        changed.attributes_changed,
        "the untracked attributes file is seen: {changed:?}"
    );
    remove(root.as_path());
}

/// A committed repository with the tracked file `kept/file.txt`,
/// below `root`,
/// and the ignore rule for `ignored.txt`.
fn a_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::create_dir(repo.join("kept")).expect("the tracked folder");
    std::fs::write(repo.join("kept/file.txt"), b"one\n").expect("the tracked file");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("the ignore rule");
    git(
        repo.as_path(),
        &["add", "--", "kept/file.txt", ".gitignore"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    return repo;
}

/// Write one file below the repository,
/// with the folders above it.
fn untracked(
    repo: &Path,
    path: &str,
) {
    let file: PathBuf = repo.join(path);
    std::fs::create_dir_all(file.parent().expect("a folder above the file")).expect("the folders");
    std::fs::write(file, b"* text\n").expect("the file");
}

/// The answer `changed_paths` gives for `repo`,
/// and how many `git ls-files` processes it took,
/// with a Git that records each start below `root`.
fn judged(
    root: &Path,
    repo: &Path,
) -> (ChangedPaths, usize) {
    let (context, log) = recording_context(root);
    let changed: ChangedPaths = changed_paths(&context, repo).expect("the status answers");
    let listings: usize = recorded_starts(log.as_path())
        .iter()
        .filter(|start| return start.contains("ls-files"))
        .count();
    std::fs::remove_file(log.as_path()).expect("the log of this judgement");
    return (changed, listings);
}

/// Whether Git's own listing names an untracked attributes file:
/// what `attributes_changed` must say of a repository whose tracked attributes files are unchanged.
fn git_lists_an_attributes_file(repo: &Path) -> bool {
    return !git_output(
        repo,
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            ":(glob)**/.gitattributes",
        ],
    )
    .stdout
    .is_empty();
}

/// An untracked attributes file beside tracked files is named by the status itself,
/// so no listing is started.
#[test]
fn an_attributes_file_beside_tracked_files_is_seen_by_the_status_alone() {
    let root: PathBuf = fixture("changed-paths-beside-tracked");
    let repo: PathBuf = a_repository(root.as_path());
    untracked(repo.as_path(), "kept/.gitattributes");
    let (changed, listings) = judged(root.as_path(), repo.as_path());
    assert!(changed.attributes_changed, "{changed:?}");
    assert!(git_lists_an_attributes_file(repo.as_path()));
    assert_eq!(listings, 0, "the status names the file");
    remove(root.as_path());
}

/// Below a wholly untracked folder the status names no file,
/// so the folder is searched and Git is asked where the name stands there:
/// its answer counts a file no rule ignores,
/// and neither an ignored one nor one inside a repository of its own.
#[test]
fn an_attributes_file_below_an_untracked_folder_is_judged_as_gits_listing_judges_it() {
    for (name, paths, expected) in [
        ("listed", vec!["loose/deeper/.gitattributes"], true),
        (
            "ignored",
            vec!["loose/ignored/.gitattributes", "loose/file.txt"],
            false,
        ),
        ("nested", vec!["nested/.gitattributes"], false),
    ] {
        let root: PathBuf = fixture(format!("changed-paths-folder-{name}").as_str());
        let repo: PathBuf = a_repository(root.as_path());
        if name == "nested" {
            std::fs::create_dir(repo.join("nested")).expect("the repository's folder");
            git(repo.join("nested").as_path(), &["init", "--quiet"]);
        }
        for path in paths {
            untracked(repo.as_path(), path);
        }
        let (changed, listings) = judged(root.as_path(), repo.as_path());
        assert_eq!(changed.attributes_changed, expected, "{name}: {changed:?}");
        assert_eq!(
            git_lists_an_attributes_file(repo.as_path()),
            expected,
            "{name}"
        );
        assert_eq!(listings, 1, "{name}: the folder holds the name");
        remove(root.as_path());
    }
}

/// Untracked folders,
/// files and a repository of its own,
/// none with an attributes file:
/// the status answers alone,
/// and its untracked names are the ones Git's collapsed listing gives.
#[test]
fn untracked_folders_without_an_attributes_file_start_no_listing() {
    let root: PathBuf = fixture("changed-paths-no-attributes");
    let repo: PathBuf = a_repository(root.as_path());
    for path in [
        "loose/deeper/file.txt",
        "kept/new.txt",
        "top.txt",
        "kept/below/file.txt",
    ] {
        untracked(repo.as_path(), path);
    }
    std::fs::create_dir(repo.join("nested")).expect("the repository's folder");
    git(repo.join("nested").as_path(), &["init", "--quiet"]);
    untracked(repo.as_path(), "nested/file.txt");
    let (changed, listings) = judged(root.as_path(), repo.as_path());
    assert!(!changed.attributes_changed, "{changed:?}");
    assert_eq!(listings, 0, "nothing of the name stands anywhere");
    let collapsed: Vec<u8> = git_output(
        repo.as_path(),
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "--directory",
            "--no-empty-directory",
            "-z",
        ],
    )
    .stdout;
    let mut names: Vec<u8> = Vec::new();
    for name in &changed.untracked {
        names.extend_from_slice(name.as_slice());
        names.push(0);
    }
    assert_eq!(
        String::from_utf8_lossy(names.as_slice()),
        String::from_utf8_lossy(collapsed.as_slice())
    );
    remove(root.as_path());
}

/// A repository whose untracked cache still lists `kept/.gitattributeX`
/// after that file was renamed to `kept/.gitattributes`,
/// with the tracked folder's time put back so Git does not notice the rename.
fn a_repository_with_a_stale_untracked_cache(root: &Path) -> PathBuf {
    let repo: PathBuf = a_repository(root);
    git(repo.as_path(), &["config", "core.untrackedCache", "true"]);
    git(repo.as_path(), &["config", "core.trustctime", "false"]);
    let before_rename: &str = "kept/.gitattributeX";
    untracked(repo.as_path(), before_rename);
    // An hour in the past: Git does not trust a folder time that is as new as its index.
    let held: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3_600);
    let folder: std::fs::File = std::fs::File::open(repo.join("kept")).expect("the folder opens");
    folder.set_modified(held).expect("the folder's time");
    git(repo.as_path(), &["status", "--porcelain"]);
    std::fs::rename(repo.join(before_rename), repo.join("kept/.gitattributes"))
        .expect("the rename");
    folder.set_modified(held).expect("the folder's time again");
    return repo;
}

/// What:
///  The status leaves the repository's own untracked cache setting in charge
///  and writes no index:
///  a stale cache hides the renamed attributes file from this status,
///  and turning the repository's cache off makes the next status list it.
/// Why:
///  The status opens with no override of `core.untrackedCache`,
///  so a folder the person's repository lets Git trust is not read again for it.
///  The counts this branch already judged the source by come from the same cached status,
///  and a `.gitattributes` file a stale cache hides is met by the restore's proof,
///  which refuses and loses nothing.
///  The fixture makes the cache stale on purpose:
///  a file is renamed to the attributes name,
///  of the same length,
///  inside a tracked folder whose modification time is then put back,
///  with `core.trustctime` off,
///  so Git's own cached status still lists the old name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(cachedStatus()).not.toContain('.gitattributes'); expect(changedPaths(repo).attributesChanged).toBe(false);
/// git(repo, ['config', 'core.untrackedCache', 'false']); expect(changedPaths(repo).attributesChanged).toBe(true);
/// ```
#[test]
fn the_repositorys_untracked_cache_setting_decides_what_the_status_lists_and_the_index_is_not_written()
 {
    let root: PathBuf = fixture("changed-paths-stale-cache");
    let repo: PathBuf = a_repository_with_a_stale_untracked_cache(root.as_path());
    let cached: Vec<u8> = git_output(
        repo.as_path(),
        &["--no-optional-locks", "status", "--porcelain=v1", "-z"],
    )
    .stdout;
    assert!(
        String::from_utf8_lossy(cached.as_slice()).contains("kept/.gitattributeX"),
        "the fixture's cache is stale: {}",
        String::from_utf8_lossy(cached.as_slice())
    );
    let index: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the index");
    let cached_changes: ChangedPaths =
        changed_paths(&git_context(), repo.as_path()).expect("the status answers");
    assert!(
        !cached_changes.attributes_changed,
        "the repository's cache hides the renamed file: {cached_changes:?}"
    );
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("the index"),
        index,
        "the person's index and its cache are left as they were"
    );
    git(repo.as_path(), &["config", "core.untrackedCache", "false"]);
    let fresh_changes: ChangedPaths =
        changed_paths(&git_context(), repo.as_path()).expect("the status answers");
    assert!(
        fresh_changes.attributes_changed,
        "the repository's own setting turns the cache off: {fresh_changes:?}"
    );
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("the index"),
        index,
        "a status without the cache still writes no index"
    );
    remove(root.as_path());
}

/// What:
///  A fixture Git's status does not read the person's global ignore file,
///  so a stale cache the fixture made stays stale when the program's status reads it.
/// Why:
///  The test process inherits a HOME whose `~/.config/git/ignore` a production Git start reads,
///  while the fixture's cache is made without one;
///  that file changes the excludes hash and makes Git read the whole tree,
///  so the status sees the renamed file on a computer that has such a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(changedPaths(contextWithPersonHome, repo).attributesChanged).toBe(false);
/// ```
#[test]
fn the_persons_global_ignore_does_not_invalidate_the_fixtures_untracked_cache() {
    let root: PathBuf = fixture("changed-paths-global-ignore");
    let repo: PathBuf = a_repository_with_a_stale_untracked_cache(root.as_path());
    let person_home: PathBuf = root.join("person-home");
    let config: PathBuf = person_home.join(".config/git");
    std::fs::create_dir_all(config.as_path()).expect("the person's configuration folder");
    std::fs::write(config.join("ignore"), b"*.unused\n").expect("the person's global ignore");
    let mut context = git_context();
    context
        .overlay
        .push((OsString::from("HOME"), person_home.into_os_string()));
    let changed: ChangedPaths =
        changed_paths(&context, repo.as_path()).expect("the status answers");
    assert!(
        !changed.attributes_changed,
        "the fixture's cache is trusted: {changed:?}"
    );
    remove(root.as_path());
}

/// What:
///  The status start of `changed_paths` carries no override of the repository's untracked cache.
/// Why:
///  The add inherits the setting of the person's repository through this start;
///  an override here would make that setting stop counting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(starts.some((start) => start.includes('status') && start.includes('untrackedCache'))).toBe(false);
/// ```
#[test]
fn the_status_start_carries_no_untracked_cache_override() {
    let root: PathBuf = fixture("changed-paths-status-words");
    let repo: PathBuf = a_repository(root.as_path());
    let (context, log) = recording_context(root.as_path());
    let _changed: ChangedPaths =
        changed_paths(&context, repo.as_path()).expect("the status answers");
    let starts: Vec<String> = recorded_starts(log.as_path());
    let status_starts: Vec<&String> = starts
        .iter()
        .filter(|start| return start.contains(" status "))
        .collect();
    assert_eq!(status_starts.len(), 1, "{starts:?}");
    assert!(
        status_starts[0].ends_with(
            " status --porcelain=v2 -z --untracked-files=normal --ignored=matching --no-renames"
        ),
        "the status carries the wrapper's words alone: {status_starts:?}"
    );
    assert!(
        !starts
            .iter()
            .any(|start| return start.contains("untrackedCache")),
        "no start overrides the repository's untracked cache: {starts:?}"
    );
    remove(root.as_path());
}
