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
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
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
        Some(bin.as_os_str()),
        &start,
    );
    return (root, bin, answer, notice);
}

/// What:
///  A recorded answer names package paths and the wrapper drops one holding a tracked file and one leaving the folder.
/// Why:
///  The wrapper never trusts chromapm's answer for safety it can check itself.
#[test]
fn a_recorded_answer_leaves_out_only_untracked_paths_in_the_folder() {
    let recorded: &[u8] = b"package/x/.cache\0target/debug/incremental\0tracked/inside\0../outside\0/absolute\0";
    let (root, _bin, answer, notice): (PathBuf, PathBuf, PackageLeaveOuts, Option<String>) =
        prints_recorded("leaves-out-answer", recorded);
    assert!(notice.is_none(), "{notice:?}");
    assert!(answer.skips(b"package/x/.cache"), "a cache is named");
    assert!(
        answer.skips(b"package/x/.cache/typescript/info"),
        "and its children are left out"
    );
    assert!(
        answer.skips(b"target/debug/incremental"),
        "a build folder is named"
    );
    assert!(
        !answer.skips(b"tracked/inside"),
        "a path holding a tracked file is not left out"
    );
    assert!(
        !answer.skips(b"../outside"),
        "a path out of the folder is not left out"
    );
    assert!(!answer.skips(b"/absolute"), "an absolute path is not left out");
    let prune: Prune = Prune::main_checkout().with_package_leave_outs(Arc::new(answer));
    assert!(prune.skips_path(b"package/x/.cache/typescript/info"));
    assert!(!prune.skips_path(b".pnpm-store"));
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
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source.as_path(),
        &[],
        Some(bin.as_os_str()),
        &start,
    );
    assert!(!answer.skips(b".pnpm-store"));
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
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source.as_path(),
        &[],
        Some(bin.as_os_str()),
        &start,
    );
    assert!(!answer.skips(b".pnpm-store"));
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
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        source.as_path(),
        &[],
        Some(bin.as_os_str()),
        &start,
    );
    assert!(!answer.skips(b".pnpm-store"));
    let line: String = notice.expect("one line says why");
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains("chromapm leaves-out:"), "{line}");
    assert!(line.contains("cannot read the tracked paths file"), "{line}");
    assert!(line.contains("leaves-out"), "{line}");
    remove(root.as_path());
}
