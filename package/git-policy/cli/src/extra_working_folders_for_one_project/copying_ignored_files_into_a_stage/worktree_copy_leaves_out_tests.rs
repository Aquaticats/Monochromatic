//! What:
//!  Controls of the package leave-outs a copy asks chromapm for:
//!  a recorded answer,
//!  a missing chromapm,
//!  a chromapm too old to know the command,
//!  and one that ends with an error.
//! Why:
//!  A worktree is made in every case;
//!  only a real answer leaves out package state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [answer, notice] = packageLeaveOuts(folder, tracked, searchPath, start);
//! ```

use super::*;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_chromapm_question::package_leave_outs;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::PathBuf;
use std::sync::Arc;

/// What:
///  One fixture folder with a stand-in chromapm that prints a recorded answer.
/// Why:
///  Every control asks the same way;
///  only the stand-in's exit and words change.
fn fixture_with_stand_in(
    name: &str,
    script: &str,
    recorded: &[u8],
) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin folder");
    executable(bin.join("chromapm").as_path(), script.as_bytes());
    let answer: PathBuf = root.join("recorded-answer");
    std::fs::write(answer.as_path(), recorded).expect("recorded answer");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.as_path()).expect("source folder");
    return (root, bin);
}

/// A stand-in that prints the recorded answer and exits 0.
fn prints_recorded(
    name: &str,
    recorded: &[u8],
) -> (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) {
    let (root, bin) = fixture_with_stand_in(
        name,
        "#!/bin/sh\nexec cat \"$(dirname \"$0\")/../recorded-answer\"\n",
        recorded,
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source.as_path(),
        &[b"tracked/inside/holds.txt".to_vec()],
        false,
        Some(bin.as_os_str()),
        &start,
    );
    return (root, bin, answer, notice);
}

/// A stand-in and one explicit tracked list.
fn fixture_with_answer(
    name: &str,
    recorded: &[u8],
    tracked: &[Vec<u8>],
) -> (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) {
    let (root, bin) = fixture_with_stand_in(
        name,
        "#!/bin/sh\nexec cat \"$(dirname \"$0\")/../recorded-answer\"\n",
        recorded,
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source.as_path(),
        tracked,
        false,
        Some(bin.as_os_str()),
        &start,
    );
    return (root, bin, answer, notice);
}

/// What:
///  A tracked neighbour sorting just after a path is still found by the prefix search.
/// Why:
///  `a/b-c` sorts between `a/b` and `a/b/x`,
///  so only the first entry at or after `path/` answers this.
#[test]
fn a_tracked_neighbour_sorting_between_does_not_hide_a_tracked_child() {
    let (root, _bin, answer, notice): (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) =
        fixture_with_answer(
            "leaves-out-neighbour",
            b"a/b\0",
            &[b"a/b-c".to_vec(), b"a/b/x".to_vec()],
        );
    assert!(!answer.skips(b"a/b"));
    let line: String = notice.expect("one line names the first dropped path");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("a/b"), "{line}");
    remove(root.as_path());
}

/// What:
///  A path that leaves the folder is dropped and the one line names it.
/// Why:
///  The answer from a wrong chromapm is not trusted and the person reads what it named.
#[test]
fn a_path_out_of_the_folder_is_dropped_and_named() {
    let (root, _bin, answer, notice): (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) =
        prints_recorded("leaves-out-outside", b"../outside\0");
    assert!(!answer.skips(b"../outside"));
    let line: String = notice.expect("one line names the dropped path");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("../outside"), "{line}");
    remove(root.as_path());
}

/// What:
///  A recorded answer names package paths and the wrapper drops one holding a tracked file and one leaving the folder.
/// Why:
///  The wrapper never trusts chromapm's answer for safety it can check itself.
#[test]
fn a_recorded_answer_leaves_out_only_untracked_paths_in_the_folder() {
    let recorded: &[u8] =
        b"package-state/store\0build-state/out\0tracked/inside\0../outside\0/absolute\0";
    let (root, _bin, answer, notice): (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) =
        prints_recorded("leaves-out-answer", recorded);
    let line: String = notice.expect("one line names the first dropped path");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("tracked/inside"), "{line}");
    assert!(
        answer.skips(b"package-state/store"),
        "package state is named"
    );
    assert!(
        answer.skips(b"package-state/store/child"),
        "and its children are left out"
    );
    assert!(answer.skips(b"build-state/out"), "a build folder is named");
    assert!(
        !answer.skips(b"tracked/inside"),
        "a path holding a tracked file is not left out"
    );
    assert!(
        !answer.skips(b"../outside"),
        "a path out of the folder is not left out"
    );
    assert!(
        !answer.skips(b"/absolute"),
        "an absolute path is not left out"
    );
    let prune: Prune = Prune::main_checkout().with_package_leave_outs(Arc::new(answer));
    assert!(prune.skips_path(b"package-state/store/child"));
    assert!(!prune.skips_path(b"other-state/kept"));
    remove(root.as_path());
}

/// What:
///  With no chromapm in reach the copy leaves out nothing for package reasons and gives one line.
/// Why:
///  A machine without chromapm still makes its worktrees.
#[test]
fn an_absent_chromapm_leaves_out_nothing_for_packages_and_says_so_once() {
    let root: PathBuf = fixture("leaves-out-absent");
    let bin: PathBuf = root.join("empty-bin");
    std::fs::create_dir_all(bin.as_path()).expect("empty bin");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.as_path()).expect("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs(source.as_path(), &[], false, Some(bin.as_os_str()), &start);
    assert!(!answer.skips(b"package-state/store"));
    let line: String = notice.expect("one line says why");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("chromapm"), "{line}");
    remove(root.as_path());
}

/// What:
///  An old chromapm that does not know `leaves-out` gives no package leave-outs and one line.
/// Why:
///  Its clap parser refuses the unknown subcommand with status 2.
#[test]
fn an_old_chromapm_leaves_out_nothing_for_packages_and_says_so_once() {
    let (root, _bin) = fixture_with_stand_in(
        "leaves-out-old",
        "#!/bin/sh\necho \"error: unrecognized subcommand 'leaves-out'\" >&2\nexit 2\n",
        b"",
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let bin: PathBuf = root.join("bin");
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs(source.as_path(), &[], false, Some(bin.as_os_str()), &start);
    assert!(!answer.skips(b"package-state/store"));
    let line: String = notice.expect("one line says why");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("chromapm"), "{line}");
    remove(root.as_path());
}

/// What:
///  A chromapm that ends with an error gives no package leave-outs and one line naming its reason and command.
/// Why:
///  The person sees chromapm's own refusal without the copy failing.
#[test]
fn a_failing_chromapm_leaves_out_nothing_for_packages_and_names_its_reason() {
    let (root, _bin) = fixture_with_stand_in(
        "leaves-out-error",
        "#!/bin/sh\necho 'chromapm leaves-out: cannot read the tracked paths file /x: No such file or directory' >&2\nexit 1\n",
        b"",
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let bin: PathBuf = root.join("bin");
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs(source.as_path(), &[], false, Some(bin.as_os_str()), &start);
    assert!(!answer.skips(b"package-state/store"));
    let line: String = notice.expect("one line says why");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("chromapm leaves-out:"), "{line}");
    assert!(
        line.contains("cannot read the tracked paths file"),
        "{line}"
    );
    assert!(line.contains("leaves-out"), "{line}");
    remove(root.as_path());
}

/// What:
/// The ordinary copy asks chromapm for whole Cargo build folders,
/// while a clone does not.
/// Why:
/// A build folder is copied at a package's first build,
/// so only the file-by-file copy leaves it out whole.
#[test]
fn only_the_ordinary_copy_asks_for_whole_cargo_build_folders() {
    assert!(
        CopySelection::MainCheckout.asks_for_whole_cargo_build_folders(),
        "the ordinary main-checkout copy asks for whole build folders"
    );
    assert!(
        CopySelection::Ignored.asks_for_whole_cargo_build_folders(),
        "the ordinary linked copy asks for whole build folders"
    );
    assert!(
        !CopySelection::Paths(Vec::new()).asks_for_whole_cargo_build_folders(),
        "a named-path copy asks for no build folder"
    );
    assert!(
        !Prune::main_checkout().skips_path(b"target/debug/incremental"),
        "the snapshot rule keeps the filtered parts for its repair"
    );
}

/// What:
/// The chromapm command carries `--whole-build-folders` only when asked.
/// Why:
/// A clone or snapshot asks chromapm without that option and keeps the filtered parts.
#[test]
fn the_whole_build_folders_option_is_passed_only_when_asked() {
    let (root, bin) = fixture_with_stand_in(
        "leaves-out-whole-flag",
        "#!/bin/sh\ncase \" $* \" in *\" --whole-build-folders \"*) exec cat \"$(dirname \"$0\")/../recorded-answer\" ;; *) echo 'missing --whole-build-folders' >&2; exit 3 ;; esac\n",
        b"target\0",
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let (whole, whole_notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs(source.as_path(), &[], true, Some(bin.as_os_str()), &start);
    assert!(whole.skips(b"target"), "{whole_notice:?}");
    assert!(whole_notice.is_none(), "{whole_notice:?}");

    let (root2, bin2) = fixture_with_stand_in(
        "leaves-out-no-whole-flag",
        "#!/bin/sh\ncase \" $* \" in *\" --whole-build-folders \"*) echo 'unexpected --whole-build-folders' >&2; exit 3 ;; *) exec cat \"$(dirname \"$0\")/../recorded-answer\" ;; esac\n",
        b"target/debug/incremental\0",
    );
    let source2: PathBuf = root2.join("source");
    let start2: Result<PathBuf, String> = Ok(root2.clone());
    let (filtered, filtered_notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source2.as_path(),
        &[],
        false,
        Some(bin2.as_os_str()),
        &start2,
    );
    assert!(
        filtered.skips(b"target/debug/incremental"),
        "{filtered_notice:?}"
    );
    assert!(filtered_notice.is_none(), "{filtered_notice:?}");
    remove(root.as_path());
    remove(root2.as_path());
}

/// What:
/// The chromapm question always asks for whole Cargo build folders.
/// Why:
/// The Git program copies no Cargo build folder for a new worktree,
/// so every copy route leaves each target folder out whole.
#[test]
fn every_copy_route_asks_for_whole_cargo_build_folders() {
    let (root, bin) = fixture_with_stand_in(
        "leaves-out-whole-always",
        "#!/bin/sh\ncase \" $* \" in *\" --whole-build-folders \"*) exec cat \"$(dirname \"$0\")/../recorded-answer\" ;; *) echo 'missing --whole-build-folders' >&2; exit 3 ;; esac\n",
        b"target\0",
    );
    let source: PathBuf = root.join("source");
    let start: Result<PathBuf, String> = Ok(root.clone());
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs(source.as_path(), &[], false, Some(bin.as_os_str()), &start);
    assert!(answer.skips(b"target"), "{notice:?}");
    assert!(notice.is_none(), "{notice:?}");
    remove(root.as_path());
}

/// What:
/// An unreadable index gives no tracked paths at all.
/// Why:
/// The snapshot and clone then ask chromapm nothing instead of trusting an empty tracked list.
#[test]
fn an_unreadable_index_returns_none() {
    assert!(tracked_paths_from_index(b"not an index", 20).is_none());
}
