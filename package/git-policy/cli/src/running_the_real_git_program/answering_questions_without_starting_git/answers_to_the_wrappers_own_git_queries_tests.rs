//! Differential controls for the in-process answers:
//!  for each command line the wrapper issues,
//! standard output and exit code equal what real Git prints in the same repository,
//! in loose and packed object states,
//! index versions 2 to 4,
//! SHA-1 and SHA-256;
//!  and every state Git words differently (unmerged paths,
//! a file that became a directory,
//! a gitlink,
//!  intent-to-add,
//! a possible rename,
//! a decisive configuration key) is declined.

use super::*;
use crate::running_the_real_git_program::answering_questions_without_starting_git::query_request_answer_and_context::Answer;
use crate::running_the_real_git_program::answering_questions_without_starting_git::query_request_answer_and_context::Query;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

/// The scope facts that match the hermetic environment the fixtures give Git.
pub(crate) fn scope(root: &Path) -> ScopeEnvironment {
    return ScopeEnvironment {
        home: Some(root.join("no-home")),
        no_system: true,
        global: Some(PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)),
        ..ScopeEnvironment::default()
    };
}

/// What the readers answer for `arguments` run in `repo`.
pub(crate) fn mine(
    root: &Path,
    repo: &Path,
    arguments: &[&str],
) -> Option<Answer> {
    let given: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    return answer_with(
        &Query {
            arguments: given.as_slice(),
            directory: Some(repo),
            variables: &[],
            input: None,
        },
        Vec::new(),
        &scope(root),
    );
}

/// Require equal output and exit code with Git;
/// returns whether the readers answered.
fn compare(
    root: &Path,
    repo: &Path,
    arguments: &[&str],
) -> bool {
    let expected = git_output(repo, arguments);
    let Some(found) = mine(root, repo, arguments) else {
        return false;
    };
    assert_eq!(found.stdout, expected.stdout, "{arguments:?}");
    assert_eq!(found.stderr, expected.stderr, "{arguments:?}");
    assert_eq!(Some(found.code), expected.status.code(), "{arguments:?}");
    return true;
}

/// Require that the readers answer and equal Git.
pub(crate) fn answered(
    root: &Path,
    repo: &Path,
    arguments: &[&str],
) {
    assert!(
        compare(root, repo, arguments),
        "the readers declined {arguments:?}"
    );
}

/// Require that the readers decline.
pub(crate) fn declined(
    root: &Path,
    repo: &Path,
    arguments: &[&str],
) {
    assert!(
        mine(root, repo, arguments).is_none(),
        "the readers answered {arguments:?} but must leave it to Git"
    );
}

/// The text of `git <arguments>` without its final newline.
pub(crate) fn text(
    repo: &Path,
    arguments: &[&str],
) -> String {
    return String::from_utf8(git_output(repo, arguments).stdout)
        .expect("UTF-8")
        .trim_end()
        .to_string();
}

/// A repository with a first commit of varied entries and a staged second state:
/// modified,
/// mode-changed,
/// type-changed,
/// deleted and added paths,
/// including a non-UTF-8 name and a name with a space.
fn staged_repository(
    root: &Path,
    name: &str,
    format: &str,
) -> PathBuf {
    let repo = root.join(name);
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            &format!("--object-format={format}"),
        ],
    );
    std::fs::create_dir_all(repo.join("dir/sub")).expect("dirs");
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    std::fs::write(repo.join("exec.sh"), "#!/bin/sh\n").expect("exec");
    std::os::unix::fs::symlink("a.txt", repo.join("link")).expect("link");
    std::fs::write(repo.join("dir/b.txt"), "bee\n").expect("b");
    std::fs::write(repo.join("dir/sub/c.txt"), "sea\n").expect("c");
    std::fs::write(repo.join("sp ace.txt"), "space\n").expect("space");
    std::fs::write(
        repo.join(std::ffi::OsString::from_vec(vec![b'r', 0xff, b'.', b't'])),
        "raw\n",
    )
    .expect("raw");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    std::fs::write(repo.join("a.txt"), "one\ntwo\n").expect("edit");
    std::fs::set_permissions(
        repo.join("exec.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("chmod");
    std::fs::remove_file(repo.join("link")).expect("rm link");
    std::fs::write(repo.join("link"), "now a file\n").expect("file");
    std::fs::remove_file(repo.join("dir/b.txt")).expect("rm b");
    std::fs::write(repo.join("dir/sub/new.txt"), "new\n").expect("new");
    std::fs::write(repo.join("z-added.txt"), "z\n").expect("z");
    git(repo.as_path(), &["add", "--all"]);
    return repo;
}

/// Every command line of the shapes the wrapper issues,
/// against the staged repository.
fn all_shapes(
    root: &Path,
    repo: &Path,
) {
    let head = text(repo, &["rev-parse", "HEAD"]);
    let tree = text(repo, &["rev-parse", "HEAD^{tree}"]);
    answered(root, repo, &["ls-files", "--stage", "-z", "--full-name"]);
    answered(root, repo, &["ls-files", "--stage", "-z"]);
    answered(root, repo, &["ls-files", "--unmerged", "-z"]);
    answered(
        root,
        repo,
        &[
            "ls-files",
            "--stage",
            "-z",
            "--full-name",
            "--",
            ":(top,literal)a.txt",
        ],
    );
    answered(
        root,
        repo,
        &[
            "ls-files",
            "--stage",
            "-z",
            "--full-name",
            "--",
            ":(top,literal)dir",
        ],
    );
    answered(
        root,
        repo,
        &[
            "ls-files",
            "--stage",
            "-z",
            "--full-name",
            "--",
            "dir/sub",
            "sp ace.txt",
        ],
    );
    answered(
        root,
        repo,
        &[
            "--no-literal-pathspecs",
            "ls-files",
            "--stage",
            "-z",
            "--full-name",
            "--",
            ":/",
        ],
    );
    for object in [head.as_str(), tree.as_str()] {
        answered(
            root,
            repo,
            &[
                "diff-index",
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                object,
            ],
        );
        answered(
            root,
            repo,
            &[
                "diff-index",
                "--cached",
                "--raw",
                "-z",
                "--no-renames",
                "--no-abbrev",
                object,
            ],
        );
        for filter in ["A", "D", "M", "T", "AD", "MT"] {
            let option = format!("--diff-filter={filter}");
            answered(
                root,
                repo,
                &[
                    "diff-index",
                    "--cached",
                    "--name-only",
                    &option,
                    "-z",
                    object,
                ],
            );
            answered(
                root,
                repo,
                &[
                    "diff-index",
                    "--cached",
                    "--raw",
                    "--no-abbrev",
                    "--no-renames",
                    "-z",
                    &option,
                    object,
                    "--",
                    "a.txt",
                ],
            );
        }
        answered(
            root,
            repo,
            &[
                "diff-index",
                "--cached",
                "--raw",
                "-z",
                "--no-renames",
                "--no-abbrev",
                object,
                "--",
                ":(top,literal)dir/sub/new.txt",
            ],
        );
        answered(
            root,
            repo,
            &[
                "diff-index",
                "--cached",
                "--raw",
                "-z",
                "--no-renames",
                "--no-abbrev",
                object,
                "--",
                "dir",
            ],
        );
    }
    answered(
        root,
        repo,
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "-r",
            "-z",
            "-m",
            "--no-renames",
            "--no-abbrev",
            &head,
        ],
    );
    answered(root, repo, &["show", "--no-patch", "--format=%s", &head]);
}

/// All shapes agree with Git on a loose,
/// a packed and a version 4 index state,
/// in SHA-1 and SHA-256.
#[test]
fn the_shapes_equal_git_in_every_state() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::the_shapes_equal_git_in_every_state",
    ) {
        return;
    }
    let root = fixture("repo-read-query-shapes");
    for format in ["sha1", "sha256"] {
        let repo = staged_repository(root.as_path(), format, format);
        all_shapes(root.as_path(), repo.as_path());
        git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
        git(repo.as_path(), &["prune-packed"]);
        all_shapes(root.as_path(), repo.as_path());
        git(repo.as_path(), &["update-index", "--index-version", "4"]);
        all_shapes(root.as_path(), repo.as_path());
        git(repo.as_path(), &["update-index", "--index-version", "3"]);
        all_shapes(root.as_path(), repo.as_path());
    }
    remove(root.as_path());
}

/// The manifest listing equals Git's for every path its pathspec matches and every it does not,
/// with the files gone from the disk,
/// with unmerged and intent-to-add entries,
/// in a linked worktree,
/// and is left to Git below the top and with other words.
#[test]
fn the_manifest_listing_equals_git() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::the_manifest_listing_equals_git",
    ) {
        return;
    }
    let root = fixture("repo-read-query-manifests");
    let listing: [&str; 5] = ["ls-files", "-z", "--full-name", "--", "*Cargo.toml"];
    for format in ["sha1", "sha256"] {
        let repo = staged_repository(root.as_path(), format, format);
        // No manifest yet: an empty answer.
        answered(root.as_path(), repo.as_path(), &listing);
        for path in [
            "Cargo.toml",
            "dir/Cargo.toml",
            "dir/sub/Cargo.toml",
            "xCargo.toml",
            "Cargo.toml.bak",
            "cargo.toml",
            "Cargo.toml.d/inside",
            "yCargo.toml/inside",
            "*Cargo.toml/inside",
            "sp ace/Cargo.toml",
        ] {
            let file = repo.join(path);
            std::fs::create_dir_all(file.parent().expect("a folder above")).expect("folders");
            std::fs::write(file, "x\n").expect("manifest");
        }
        git(repo.as_path(), &["add", "--all"]);
        git(
            repo.as_path(),
            &["commit", "--quiet", "--message=manifests"],
        );
        answered(root.as_path(), repo.as_path(), &listing);
        std::fs::remove_file(repo.join("dir/Cargo.toml")).expect("gone from the disk");
        std::fs::write(repo.join("untracked-Cargo.toml"), "x\n").expect("untracked");
        std::fs::write(repo.join("dir/later-Cargo.toml"), "x\n").expect("intent to add");
        git(
            repo.as_path(),
            &["add", "--intent-to-add", "--", "dir/later-Cargo.toml"],
        );
        git(repo.as_path(), &["update-index", "--index-version", "4"]);
        answered(root.as_path(), repo.as_path(), &listing);
        // A linked worktree answers from its own index.
        let linked = root.join(format!("{format}-linked"));
        git(
            repo.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                linked.to_str().expect("a UTF-8 fixture path"),
            ],
        );
        std::fs::write(linked.join("only-here-Cargo.toml"), "x\n").expect("manifest");
        git(linked.as_path(), &["add", "--", "only-here-Cargo.toml"]);
        answered(root.as_path(), linked.as_path(), &listing);
        // Three stages of one manifest are three lines: two branches change it, and their merge stops.
        git(repo.as_path(), &["add", "--all"]);
        git(repo.as_path(), &["commit", "--quiet", "--message=later"]);
        git(repo.as_path(), &["branch", "other"]);
        std::fs::write(repo.join("Cargo.toml"), "ours\n").expect("ours");
        git(
            repo.as_path(),
            &["commit", "--quiet", "--message=ours", "--", "Cargo.toml"],
        );
        git(repo.as_path(), &["switch", "--quiet", "other"]);
        std::fs::write(repo.join("Cargo.toml"), "theirs\n").expect("theirs");
        git(
            repo.as_path(),
            &["commit", "--quiet", "--message=theirs", "--", "Cargo.toml"],
        );
        let merged = git_output(repo.as_path(), &["merge", "--quiet", "main"]);
        assert_eq!(
            merged.status.code(),
            Some(1),
            "the merge stops at the conflict"
        );
        answered(root.as_path(), repo.as_path(), &listing);
        declined(root.as_path(), repo.join("dir").as_path(), &listing);
        declined(
            root.as_path(),
            repo.as_path(),
            &["ls-files", "-z", "--", "*Cargo.toml"],
        );
        declined(
            root.as_path(),
            repo.as_path(),
            &["ls-files", "-z", "--full-name", "--", "*Cargo.lock"],
        );
        declined(
            root.as_path(),
            repo.as_path(),
            &[
                "ls-files",
                "-z",
                "--full-name",
                "--stage",
                "--",
                "*Cargo.toml",
            ],
        );
    }
    remove(root.as_path());
}

/// Subjects of one-line,
/// multi-line,
/// blank-led,
/// tab-led and body-carrying messages,
/// and a root commit's raw diff.
#[test]
fn subjects_and_root_commits_equal_git() {
    let root = fixture("repo-read-query-subjects");
    let repo = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    for (index, message) in [
        "plain",
        "two\nline subject\n\nbody text\n",
        "\n\nleading blanks\n",
        "  indented  \ttail \t\n",
        "trailing\n\n\n",
        "é ünïcode\n",
    ]
    .iter()
    .enumerate()
    {
        std::fs::write(repo.join("f.txt"), format!("{index}\n")).expect("write");
        git(repo.as_path(), &["add", "--all"]);
        git(
            repo.as_path(),
            &[
                "commit",
                "--quiet",
                "--allow-empty-message",
                "--cleanup=verbatim",
                "--message",
                message,
            ],
        );
        let head = text(repo.as_path(), &["rev-parse", "HEAD"]);
        answered(
            root.as_path(),
            repo.as_path(),
            &["show", "--no-patch", "--format=%s", &head],
        );
        answered(
            root.as_path(),
            repo.as_path(),
            &[
                "diff-tree",
                "--root",
                "--no-commit-id",
                "-r",
                "-z",
                "-m",
                "--no-renames",
                "--no-abbrev",
                &head,
            ],
        );
    }
    remove(root.as_path());
}

/// Every state whose output Git decides by more than the lists is declined.
#[test]
fn states_that_need_git_are_declined() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::states_that_need_git_are_declined",
    ) {
        return;
    }
    let root = fixture("repo-read-query-declined");
    // A file that became a directory.
    let repo = staged_repository(root.as_path(), "dir-file", "sha1");
    let head = text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=second"]);
    std::fs::remove_file(repo.join("a.txt")).expect("rm");
    std::fs::create_dir(repo.join("a.txt")).expect("dir");
    std::fs::write(repo.join("a.txt/inside"), "x\n").expect("inside");
    git(repo.as_path(), &["add", "--all"]);
    let second = text(repo.as_path(), &["rev-parse", "HEAD"]);
    declined(
        root.as_path(),
        repo.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &second],
    );
    assert!(
        compare(
            root.as_path(),
            repo.as_path(),
            &["ls-files", "--stage", "-z", "--full-name"]
        ),
        "the listing is unaffected"
    );
    // A possible rename: the porcelain declines, the plumbing answers.
    let moved = staged_repository(root.as_path(), "rename", "sha1");
    git(moved.as_path(), &["commit", "--quiet", "--message=second"]);
    git(moved.as_path(), &["mv", "sp ace.txt", "spaced.txt"]);
    let tip = text(moved.as_path(), &["rev-parse", "HEAD"]);
    declined(
        root.as_path(),
        moved.as_path(),
        &["diff", "--cached", "--name-only", "-z", &tip],
    );
    answered(
        root.as_path(),
        moved.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &tip],
    );
    // Intent-to-add.
    std::fs::write(moved.join("later.txt"), "later\n").expect("later");
    git(moved.as_path(), &["add", "--intent-to-add", "later.txt"]);
    declined(
        root.as_path(),
        moved.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &tip],
    );
    // Unmerged paths.
    let conflict = root.join("conflict");
    std::fs::create_dir(&conflict).expect("dir");
    git(
        conflict.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(conflict.join("f"), "base\n").expect("f");
    git(conflict.as_path(), &["add", "f"]);
    git(conflict.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        conflict.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(conflict.join("f"), "side\n").expect("f");
    git(
        conflict.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(conflict.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(conflict.join("f"), "main\n").expect("f");
    git(
        conflict.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    assert!(
        !git_output(conflict.as_path(), &["merge", "side"])
            .status
            .success()
    );
    let conflict_tip = text(conflict.as_path(), &["rev-parse", "HEAD"]);
    answered(
        root.as_path(),
        conflict.as_path(),
        &["ls-files", "--unmerged", "-z"],
    );
    answered(
        root.as_path(),
        conflict.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    declined(
        root.as_path(),
        conflict.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &conflict_tip],
    );
    // A merge commit and a gitlink.
    git(
        conflict.as_path(),
        &["checkout", "--quiet", "--theirs", "f"],
    );
    git(conflict.as_path(), &["add", "f"]);
    git(
        conflict.as_path(),
        &["commit", "--quiet", "--message=merged"],
    );
    let merge = text(conflict.as_path(), &["rev-parse", "HEAD"]);
    declined(
        root.as_path(),
        conflict.as_path(),
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "-r",
            "-z",
            "-m",
            "--no-renames",
            "--no-abbrev",
            &merge,
        ],
    );
    let linked = staged_repository(root.as_path(), "gitlink", "sha1");
    git(linked.as_path(), &["commit", "--quiet", "--message=second"]);
    let inner = text(linked.as_path(), &["rev-parse", "HEAD"]);
    git(
        linked.as_path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{inner},module"),
        ],
    );
    let linked_tip = text(linked.as_path(), &["rev-parse", "HEAD"]);
    declined(
        root.as_path(),
        linked.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &linked_tip],
    );
    // A decisive configuration key.
    git(repo.as_path(), &["config", "diff.orderFile", "order.txt"]);
    declined(
        root.as_path(),
        repo.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", &head],
    );
    // An unknown command line, a subdirectory start for a path-relative listing, and an object name that is not hexadecimal.
    let clean = staged_repository(root.as_path(), "unknown-shapes", "sha1");
    declined(
        root.as_path(),
        clean.as_path(),
        &["ls-files", "--stage", "-z", "--others"],
    );
    declined(
        root.as_path(),
        clean.as_path(),
        &["diff-index", "--cached", "--name-only", "-z", "HEAD"],
    );
    declined(
        root.as_path(),
        clean.as_path(),
        &[
            "diff-index",
            "--cached",
            "--name-only",
            "--diff-filter=d",
            "-z",
            &head,
        ],
    );
    declined(
        root.as_path(),
        clean.as_path(),
        &["ls-files", "--stage", "-z", "--", "*.txt"],
    );
    // A later exclusion after `:/`, a repeated `--diff-filter`, and a first `-C` that fails before a valid second one.
    declined(
        root.as_path(),
        clean.as_path(),
        &[
            "ls-files",
            "--stage",
            "-z",
            "--",
            ":/",
            ":(top,exclude)a.txt",
        ],
    );
    let clean_tip = text(clean.as_path(), &["rev-parse", "HEAD"]);
    declined(
        root.as_path(),
        clean.as_path(),
        &[
            "diff-index",
            "--cached",
            "--name-only",
            "-z",
            "--diff-filter=A",
            "--diff-filter=D",
            &clean_tip,
        ],
    );
    let nowhere = root.join("no-such-directory");
    let real = clean.to_str().expect("UTF-8");
    declined(
        root.as_path(),
        root.as_path(),
        &[
            "-C",
            nowhere.to_str().expect("UTF-8"),
            "-C",
            real,
            "ls-files",
            "--stage",
            "-z",
        ],
    );
    answered(
        root.as_path(),
        root.as_path(),
        &["-C", real, "ls-files", "--stage", "-z"],
    );
    declined(
        root.as_path(),
        clean.join("dir").as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    remove(root.as_path());
}

/// A repository whose index really is a sparse index:
/// a cone-mode checkout of one directory with `--sparse-index`.
fn sparse_index_repository(root: &Path) -> PathBuf {
    let repo = root.join("sparse");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    for directory in ["kept", "left-out/deep", "also-out"] {
        std::fs::create_dir_all(repo.join(directory)).expect("dirs");
        std::fs::write(repo.join(directory).join("f.txt"), format!("{directory}\n")).expect("file");
    }
    std::fs::write(repo.join("top.txt"), "top\n").expect("top");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    git(
        repo.as_path(),
        &["sparse-checkout", "init", "--cone", "--sparse-index"],
    );
    git(repo.as_path(), &["sparse-checkout", "set", "kept"]);
    return repo;
}

/// A real sparse index is left to Git by every query,
/// whether the configuration keys that announce it are present or not,
/// and where the readers would answer,
/// they equal Git.
#[test]
fn a_real_sparse_index_is_declined() {
    let root = fixture("repo-read-query-sparse");
    let repo = sparse_index_repository(root.as_path());
    // The fixture really is sparse: the index file carries the sparse-directory extension, which `ls-files --sparse` lists.
    let index = std::fs::read(repo.join(".git/index")).expect("index");
    assert!(
        index.windows(4).any(|window| {
            return window == b"sdir";
        }),
        "the index has no sparse-directory extension"
    );
    let listed = text(repo.as_path(), &["ls-files", "--sparse", "--stage"]);
    let full = text(repo.as_path(), &["ls-files", "--stage"]);
    assert_ne!(
        listed, full,
        "the sparse index lists a sparse directory that a full listing does not"
    );
    let head = text(repo.as_path(), &["rev-parse", "HEAD"]);
    let shapes: [Vec<&str>; 3] = [
        vec!["ls-files", "--stage", "-z", "--full-name"],
        vec!["diff-index", "--cached", "--name-only", "-z", &head],
        vec![
            "diff-index",
            "--cached",
            "--raw",
            "-z",
            "--no-renames",
            "--no-abbrev",
            &head,
        ],
    ];
    for shape in &shapes {
        declined(root.as_path(), repo.as_path(), shape);
    }
    // Without the keys that announce a sparse checkout, the index extension alone must still make the readers decline.
    let kept_lines: Vec<String> = std::fs::read_to_string(repo.join(".git/config"))
        .expect("config")
        .lines()
        .filter(|line| {
            let key = line.trim().to_ascii_lowercase();
            return !(key.starts_with("sparsecheckout")
                || key.starts_with("sparse ")
                || key.starts_with("worktreeconfig"));
        })
        .map(str::to_string)
        .collect();
    std::fs::write(repo.join(".git/config"), kept_lines.join("\n") + "\n").expect("config");
    if repo.join(".git/config.worktree").exists() {
        std::fs::remove_file(repo.join(".git/config.worktree")).expect("worktree config");
    }
    for shape in &shapes {
        assert!(
            mine(root.as_path(), repo.as_path(), shape).is_none()
                || compare(root.as_path(), repo.as_path(), shape),
            "{shape:?}"
        );
    }
    assert!(
        mine(root.as_path(), repo.as_path(), &shapes[0]).is_none(),
        "the index extension must be declined without the keys"
    );
    remove(root.as_path());
}

/// With `extensions.worktreeConfig` on,
/// the readers answer and equal Git while `config.worktree` holds nothing that changes the output,
/// and decline whenever that file sets a key that could (`core.sparseCheckout` is where
///  `git sparse-checkout` itself writes it,
/// `core.ignoreCase` and `diff.relative` change what is printed),
///  also through an include.
#[test]
fn a_worktree_config_that_sets_a_content_key_is_declined() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::a_worktree_config_that_sets_a_content_key_is_declined",
    ) {
        return;
    }
    let root = fixture("repo-read-query-worktree-config");
    let repo = staged_repository(root.as_path(), "wt", "sha1");
    git(
        repo.as_path(),
        &["config", "--local", "extensions.worktreeConfig", "true"],
    );
    let head = text(repo.as_path(), &["rev-parse", "HEAD"]);
    let shapes: [Vec<&str>; 2] = [
        vec!["ls-files", "--stage", "-z", "--full-name"],
        vec![
            "diff-index",
            "--cached",
            "--name-only",
            "-z",
            "--no-renames",
            head.as_str(),
        ],
    ];
    let worktree_file = repo.join(".git/config.worktree");
    std::fs::write(&worktree_file, "[user]\n\tname = Only Here\n").expect("config.worktree");
    for shape in &shapes {
        answered(root.as_path(), repo.as_path(), shape);
    }
    for (label, text) in [
        ("core.sparseCheckout", "[core]\n\tsparseCheckout = true\n"),
        ("core.ignoreCase", "[core]\n\tignoreCase = true\n"),
        ("diff.relative", "[diff]\n\trelative = true\n"),
        ("through an include", "[include]\n\tpath = extra\n"),
    ] {
        std::fs::write(
            repo.join(".git/extra"),
            "[core]\n\tsparseCheckoutCone = true\n[diff]\n\trelative = true\n",
        )
        .expect("extra");
        std::fs::write(&worktree_file, text).expect("config.worktree");
        for shape in &shapes {
            assert!(
                mine(root.as_path(), repo.as_path(), shape).is_none(),
                "{label}: the readers answered {shape:?} but must leave it to Git"
            );
        }
    }
    remove(root.as_path());
}

/// What a commit changed is found by reading the trees along the changed path and no others:
/// the two trees of a commit share nearly every subtree,
/// and the listing of a commit's changes used to read every file of both trees (measured:
/// 20,740 files,
/// about 1,400 trees on each side,
/// in the gate that follows every commit).
/// A repository of many directories with one changed file is the shape where the two ways differ most;
/// the answer must still equal Git's.
/// The decodes it counts belong to the whole process,
/// so the body runs in a child of its own.
#[test]
fn the_changes_of_a_commit_are_found_without_reading_the_unchanged_directories() {
    // What:     `run_the_body_in_a_child_of_its_own(module_path!(), name, body)` starts this test binary
    //           on this one test, in a process of its own, and runs `body` there; `module_path!()` is
    //           `running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests`, and the starter drops the crate's own first segment
    //           to name the test the way libtest prints it.
    //           `|| { .. }` is a closure: a block of code handed over as a value, which the starter
    //           calls once in the child and this parent never calls at all.
    // Why:      `DECODED_TOTAL` adds up every pack entry every pack of this process decoded, so a
    //           threaded run adds another test's decodes to the difference between this control's two
    //           reads and the bound on them fails for work the control never asked for (issue 6539). A
    //           child of its own holds this test alone, so the count is the control's own.
    // Gotcha:   everything the body needs is made inside it, because nothing before this call runs in
    //           the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheBodyInAChildOfItsOwn(modulePath, 'the_changes_of_a_commit_are_found_without_reading_the_unchanged_directories', () => {
    //   const root = fixture('repo-read-query-changes-only');
    //   // ... the body ...
    // });
    // ```
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_changes_of_a_commit_are_found_without_reading_the_unchanged_directories",
        || {
            let root = fixture("repo-read-query-changes-only");
            let repo = root.join("repo");
            std::fs::create_dir(&repo).expect("dir");
            git(
                repo.as_path(),
                &["init", "--quiet", "--initial-branch=main"],
            );
            let directories: usize = 40;
            for directory in 0..directories {
                std::fs::create_dir_all(repo.join(format!("d{directory}/sub"))).expect("dirs");
                std::fs::write(
                    repo.join(format!("d{directory}/sub/f.txt")),
                    format!("{directory}\n"),
                )
                .expect("file");
            }
            git(repo.as_path(), &["add", "--all"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
            std::fs::write(repo.join("d3/sub/f.txt"), "changed\n").expect("edit");
            git(
                repo.as_path(),
                &["commit", "--quiet", "--all", "--message=second"],
            );
            git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
            git(repo.as_path(), &["prune-packed"]);
            let head = text(repo.as_path(), &["rev-parse", "HEAD"]);
            let shape = [
                "diff-tree",
                "--root",
                "--no-commit-id",
                "-r",
                "-z",
                "-m",
                "--no-renames",
                "--no-abbrev",
                head.as_str(),
            ];
            let before = crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::DECODED_TOTAL
                .load(std::sync::atomic::Ordering::Relaxed);
            answered(root.as_path(), repo.as_path(), &shape);
            let decoded = crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::DECODED_TOTAL
                .load(std::sync::atomic::Ordering::Relaxed)
                - before;
            // Positive control: the repository has more directories than the changed path is deep, so reading all of both trees would
            // decode more entries than there are directories.
            assert!(decoded > 0, "the answer reads the pack");
            assert!(
                decoded < directories as u64,
                "only the trees along the changed path are read, not every directory: {decoded} entries decoded"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  The index at `path` with the extension `signature` and `body` added before its trailer,
///  its trailer recomputed,
/// as a newer Git writes an extension the readers do not know.
/// Why:
///   The finding this control pins is a shape no Git on the gate image writes yet,
/// so the control builds it the way the format allows:
/// a signature,
/// a big-endian length,
/// the body,
/// then the checksum of everything before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withIndexExtension(indexPath, 'ZZZZ', Uint8Array.from([1, 2, 3, 4]));
/// ```
fn with_index_extension(
    path: &Path,
    signature: &[u8; 4],
    body: &[u8],
) {
    let bytes: Vec<u8> = std::fs::read(path).expect("the index");
    let (content, trailer) = bytes.split_at(bytes.len() - 20);
    let mut extended: Vec<u8> = content.to_vec();
    extended.extend_from_slice(signature);
    extended.extend_from_slice(&(body.len() as u32).to_be_bytes());
    extended.extend_from_slice(body);
    let digest: [u8; 20] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(extended.as_slice());
    assert_eq!(
        digest.len(),
        trailer.len(),
        "the fixture's index is a SHA-1 one"
    );
    extended.extend_from_slice(digest.as_slice());
    std::fs::write(path, extended).expect("write the extended index");
}

/// An index carrying an optional extension the readers do not know is left to Git:
/// Git words the extension on standard error,
/// and an answer that stays silent is not Git's.
#[test]
fn an_unknown_index_extension_is_declined() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::an_unknown_index_extension_is_declined",
    ) {
        return;
    }
    let root = fixture("repo-read-query-unknown-extension");
    let repo = staged_repository(root.as_path(), "unknown", "sha1");
    with_index_extension(repo.join(".git/index").as_path(), b"ZZZZ", b"body");
    let said: String =
        String::from_utf8(git_output(repo.as_path(), &["ls-files", "--stage", "-z"]).stderr)
            .expect("UTF-8");
    assert_eq!(
        said, "ignoring ZZZZ extension\n",
        "Git words this extension on standard error and still answers"
    );
    let answered = compare(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    assert!(
        !answered,
        "the readers must leave an extension whose words they do not reproduce to Git"
    );
    remove(root.as_path());
}

/// The extensions Git reads without a word are still answered,
/// each as real Git itself writes it:
/// `TREE` in every index,
/// `UNTR` after a status with the untracked cache on,
/// `EOIE` after an index write that records the end of the entries,
/// `REUC` after a conflict is resolved,
/// and `FSMN` in the shape `write_fsmonitor` writes.
#[test]
fn the_index_extensions_git_reads_silently_are_answered() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::the_index_extensions_git_reads_silently_are_answered",
    ) {
        return;
    }
    let root = fixture("repo-read-query-known-extensions");
    let repo = staged_repository(root.as_path(), "known", "sha1");
    answered(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    git(
        repo.as_path(),
        &["-c", "core.untrackedCache=true", "status", "--porcelain"],
    );
    assert!(
        std::fs::read(repo.join(".git/index"))
            .expect("index")
            .windows(4)
            .any(|window| {
                return window == b"UNTR";
            }),
        "the untracked cache is in the index"
    );
    answered(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    git(
        repo.as_path(),
        &[
            "-c",
            "index.recordEndOfIndexEntries=true",
            "-c",
            "index.recordOffsetTable=true",
            "update-index",
            "--index-version",
            "4",
        ],
    );
    assert!(
        std::fs::read(repo.join(".git/index"))
            .expect("index")
            .windows(4)
            .any(|window| {
                return window == b"EOIE";
            }),
        "the end-of-index-entries table is in the index"
    );
    answered(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    let conflicted = root.join("resolved");
    std::fs::create_dir(&conflicted).expect("dir");
    git(
        conflicted.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(conflicted.join("f"), "base\n").expect("f");
    git(conflicted.as_path(), &["add", "f"]);
    git(
        conflicted.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        conflicted.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(conflicted.join("f"), "side\n").expect("f");
    git(
        conflicted.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(conflicted.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(conflicted.join("f"), "main\n").expect("f");
    git(
        conflicted.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    assert!(
        !git_output(conflicted.as_path(), &["merge", "side"])
            .status
            .success(),
        "the merge conflicts"
    );
    git(
        conflicted.as_path(),
        &["checkout", "--quiet", "--theirs", "f"],
    );
    git(conflicted.as_path(), &["add", "f"]);
    assert!(
        std::fs::read(conflicted.join(".git/index"))
            .expect("index")
            .windows(4)
            .any(|window| {
                return window == b"REUC";
            }),
        "the resolve-undo record is in the index"
    );
    answered(
        root.as_path(),
        conflicted.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    with_index_extension(
        repo.join(".git/index").as_path(),
        b"FSMN",
        crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::file_system_monitor_extension::write_fsmonitor(b"token", &[]).as_slice(),
    );
    assert_eq!(
        git_output(repo.as_path(), &["ls-files", "--stage", "-z"]).stderr,
        Vec::<u8>::new(),
        "Git reads this fsmonitor extension without a word"
    );
    answered(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    remove(root.as_path());
}

/// Where the body of extension `signature` starts in an index.
fn extension_body(
    bytes: &[u8],
    signature: &[u8; 4],
) -> usize {
    return bytes
        .windows(4)
        .position(|window| {
            return window == signature;
        })
        .expect("the extension is in the index")
        + 8;
}

/// An offset table (`IEOT`) whose version Git words is left to Git.
/// Why:
///   Git reads the table only when `index.threads` turns threaded loading on,
///   and prints `error: invalid IEOT version 2` for a version it cannot read,
///   so an in-process answer with empty standard error is not Git's
///   (measured on Git 2.56.0:
/// the same command line without `index.threads` stays silent,
///   which is why the reader could answer it unnoticed).
#[test]
fn an_offset_table_version_git_words_is_left_to_git() {
    if !in_a_fixture_root_taking_any_name(
        "running_the_real_git_program::answering_questions_without_starting_git::answers_to_the_wrappers_own_git_queries::tests::an_offset_table_version_git_words_is_left_to_git",
    ) {
        return;
    }
    let root = fixture("repo-read-query-offset-table");
    let repo = staged_repository(root.as_path(), "offset-table", "sha1");
    git(
        repo.as_path(),
        &[
            "-c",
            "index.threads=4",
            "-c",
            "index.recordOffsetTable=true",
            "update-index",
            "--index-version",
            "4",
        ],
    );
    let index = repo.join(".git/index");
    let written = std::fs::read(index.as_path()).expect("index");
    let body = extension_body(written.as_slice(), b"IEOT");
    let mut version_two = written[..written.len() - 20].to_vec();
    version_two[body + 3] = 2;
    let digest: [u8; 20] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(version_two.as_slice());
    version_two.extend_from_slice(digest.as_slice());
    std::fs::write(index.as_path(), version_two).expect("write the index");
    let threaded = git_output(
        repo.as_path(),
        &["-c", "index.threads=4", "ls-files", "--stage", "-z"],
    );
    assert_eq!(
        String::from_utf8(threaded.stderr).expect("UTF-8"),
        "error: invalid IEOT version 2\n",
        "Git words the version it cannot read and answers anyway"
    );
    assert_eq!(threaded.status.code(), Some(0), "Git still answers");
    assert!(
        mine(
            root.as_path(),
            repo.as_path(),
            &["ls-files", "--stage", "-z", "--full-name"]
        )
        .is_none(),
        "the readers must leave an index whose offset table Git words to Git"
    );
    // The same file as Git wrote it, with threaded loading named, is answered and equal to Git's.
    std::fs::write(index.as_path(), written.as_slice()).expect("restore the index");
    let expected = git_output(
        repo.as_path(),
        &[
            "-c",
            "index.threads=4",
            "ls-files",
            "--stage",
            "-z",
            "--full-name",
        ],
    );
    let found = mine(
        root.as_path(),
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    )
    .expect("Git's own offset table is answered");
    assert_eq!(found.stdout, expected.stdout);
    assert_eq!(found.stderr, expected.stderr);
    remove(root.as_path());
}
