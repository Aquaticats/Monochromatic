//! Controls for `git monochromatic-git-policy-cli doctor`:
//! which entries count as traditional hooks,
//! which directories are scanned,
//! and the exit status and output of the command.

use super::*;
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor_locating_the_hooks::hook_directories_with;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::is_hook_entry;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::render_hooks;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::scan_hooks_directory;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::scan_hooks_directory_with;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::is_lfs_shim;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::lfs_shim_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::control_home;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::{
    repository,
    };
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::io::ErrorKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    state_directory,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_failed_work_section;

/// Names of the paths in a list,
/// for compact comparison.
fn names(paths: &[PathBuf]) -> Vec<String> {
    return paths
        .iter()
        .map(|path| {
            return path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
        })
        .collect();
}

/// Unpack the exit status,
/// standard output and standard error as bytes of what the doctor hands back.
fn exit_bytes_parts(finished: Finished) -> (i32, Vec<u8>, Vec<u8>) {
    return (
        finished.code,
        finished.standard_output,
        finished.standard_error,
    );
}

/// Unpack the exit status,
/// standard output and standard error of an exit action that reports text.
fn exit_parts(finished: Finished) -> (i32, String, String) {
    let (code, stdout, stderr) = exit_bytes_parts(finished);
    return (
        code,
        String::from_utf8(stdout).expect("a report of text paths"),
        String::from_utf8(stderr).expect("an explanation of text paths"),
    );
}

/// The hooks location of `cwd`,
/// located by a task of the runtime,
/// because locating it asks Git.
fn located(
    context: &GitContext,
    cwd: &Path,
) -> Result<HooksLocation, String> {
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(locate_hooks(context, cwd))
        .expect("the runtime");
}

/// Executable regular files and symbolic links are hooks;
/// samples,
/// plain files and directories are not.
#[cfg(unix)]
#[test]
fn only_executable_files_and_links_are_hooks() {
    let root: PathBuf = fixture("doctor-scan");
    let hooks: PathBuf = root.join("hooks");
    std::fs::create_dir(&hooks).expect("hooks");
    executable(hooks.join("pre-commit").as_path(), b"#!/bin/sh\n");
    executable(hooks.join("commit-msg.sample").as_path(), b"#!/bin/sh\n");
    std::fs::write(hooks.join("post-commit"), b"#!/bin/sh\n").expect("plain file");
    std::fs::create_dir(hooks.join("pre-push")).expect("directory");
    std::os::unix::fs::symlink(root.join("nowhere"), hooks.join("update")).expect("dangling link");
    std::os::unix::fs::symlink(hooks.join("pre-commit"), hooks.join("pre-rebase"))
        .expect("working link");
    std::os::unix::fs::symlink(
        hooks.join("pre-commit"),
        hooks.join("applypatch-msg.sample"),
    )
    .expect("sample link");
    let found: Vec<PathBuf> = scan_hooks_directory(hooks.as_path()).expect("scan");
    assert_eq!(
        names(found.as_slice()),
        vec!["pre-commit", "pre-rebase", "update"]
    );
    assert!(found.iter().all(|path| {
        return path.starts_with(&hooks);
    }));
    remove(root.as_path());
}

/// A directory that does not exist,
/// or is a file,
/// holds no hooks;
/// nothing is created.
#[test]
fn a_missing_or_non_directory_path_holds_no_hooks() {
    let root: PathBuf = fixture("doctor-missing");
    assert_eq!(
        scan_hooks_directory(root.join("absent").as_path()).expect("scan"),
        Vec::<PathBuf>::new()
    );
    std::fs::write(root.join("file"), b"x").expect("file");
    assert_eq!(
        scan_hooks_directory(root.join("file").as_path()).expect("scan"),
        Vec::<PathBuf>::new()
    );
    assert!(!root.join("absent").exists());
    remove(root.as_path());
}

/// A directory that cannot be read is an error,
/// not silence.
#[cfg(unix)]
#[test]
fn an_unreadable_directory_is_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("doctor-unreadable");
    let hooks: PathBuf = root.join("hooks");
    std::fs::create_dir(&hooks).expect("hooks");
    std::fs::set_permissions(&hooks, std::fs::Permissions::from_mode(0o000)).expect("seal");
    let readable_anyway: bool = std::fs::read_dir(&hooks).is_ok();
    let outcome = scan_hooks_directory(hooks.as_path());
    std::fs::set_permissions(&hooks, std::fs::Permissions::from_mode(0o700)).expect("unseal");
    // A process that ignores permission bits (root) cannot be refused, so only a refusing process proves the error.
    if !readable_anyway {
        assert!(outcome.is_err());
    }
    remove(root.as_path());
}

/// The default directory comes first,
/// the configured one follows,
/// and one directory named two ways is scanned once,
/// by the identity the file system gives it.
#[test]
fn directories_are_the_default_then_the_configured_one_once() {
    let root: PathBuf = fixture("doctor-directories");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let hooks: PathBuf = repo.join(".git/hooks");
    std::fs::create_dir(repo.join("custom")).expect("custom hooks directory");
    let plain: HooksLocation = HooksLocation {
        common_directory: repo.join(".git"),
        git_directory: repo.join(".git"),
        configured: None,
    };
    assert_eq!(hook_directories(&plain), vec![hooks.clone()]);
    let configured: HooksLocation = HooksLocation {
        common_directory: repo.join(".git"),
        git_directory: repo.join(".git"),
        configured: Some(repo.join("custom")),
    };
    assert_eq!(
        hook_directories(&configured),
        vec![hooks.clone(), repo.join("custom")]
    );
    // The same directory through another spelling of a component that exists is scanned once.
    let same: HooksLocation = HooksLocation {
        common_directory: repo.join(".git"),
        git_directory: repo.join(".git"),
        configured: Some(repo.join("./custom")),
    };
    assert_eq!(
        hook_directories(&same),
        vec![hooks.clone(), repo.join("./custom")]
    );
    // The default hooks directory named again by the configured path is one directory too.
    let itself: HooksLocation = HooksLocation {
        common_directory: repo.join(".git"),
        git_directory: repo.join(".git"),
        configured: Some(repo.join(".git/./hooks")),
    };
    assert_eq!(hook_directories(&itself), vec![hooks.clone()]);
    // A spelling whose directory does not exist is a directory that holds no hooks either way, so it is kept as given.
    let absent: HooksLocation = HooksLocation {
        common_directory: repo.join(".git"),
        git_directory: repo.join(".git"),
        configured: Some(PathBuf::from("/repo/./sub/../absent")),
    };
    assert_eq!(
        hook_directories(&absent),
        vec![hooks, PathBuf::from("/repo/./sub/../absent")]
    );
    remove(root.as_path());
}

/// The report is one pathname per line and nothing else,
/// as bytes.
#[test]
fn the_report_is_one_path_per_line() {
    assert_eq!(render_hooks(&[]), Vec::<u8>::new());
    assert_eq!(
        render_hooks(&[
            PathBuf::from("/a/hooks/pre-commit"),
            PathBuf::from("/b/update")
        ]),
        b"/a/hooks/pre-commit\n/b/update\n".to_vec()
    );
}

/// The locator asks Git,
/// so a relative `core.hooksPath` resolves against the worktree root,
/// not the current directory.
#[test]
fn a_relative_hooks_path_resolves_against_the_worktree_root() {
    let root: PathBuf = fixture("doctor-locate");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::create_dir(repo.join("sub")).expect("sub");
    let context: GitContext = git_context();
    let plain: HooksLocation = located(&context, repo.join("sub").as_path()).expect("locate");
    assert_eq!(plain.common_directory, repo.join(".git"));
    assert_eq!(plain.configured, None);
    git(
        repo.as_path(),
        &["config", "core.hooksPath", "custom-hooks"],
    );
    let relative: HooksLocation = located(&context, repo.join("sub").as_path()).expect("locate");
    assert_eq!(relative.configured, Some(repo.join("custom-hooks")));
    git(
        repo.as_path(),
        &["config", "core.hooksPath", "/elsewhere/hooks"],
    );
    let absolute: HooksLocation = located(&context, repo.as_path()).expect("locate");
    assert_eq!(absolute.configured, Some(PathBuf::from("/elsewhere/hooks")));
    remove(root.as_path());
}

/// A linked worktree shares the main repository's hooks directory.
#[test]
fn a_linked_worktree_reports_the_shared_common_directory() {
    let root: PathBuf = fixture("doctor-linked");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            linked.to_str().expect("UTF-8"),
        ],
    );
    let location: HooksLocation = located(&git_context(), linked.as_path()).expect("locate");
    assert_eq!(location.common_directory, repo.join(".git"));
    remove(root.as_path());
}

/// A bare repository has no worktree top level,
/// so a relative `core.hooksPath` resolves against its Git directory.
#[test]
fn a_relative_hooks_path_in_a_bare_repository_resolves_against_the_git_directory() {
    let root: PathBuf = fixture("doctor-bare");
    let bare: PathBuf = root.join("bare.git");
    std::fs::create_dir(bare.as_path()).expect("bare directory");
    git(
        bare.as_path(),
        &["init", "--quiet", "--bare", "--initial-branch=main"],
    );
    git(
        bare.as_path(),
        &["config", "core.hooksPath", "custom-hooks"],
    );
    let location: HooksLocation = located(&git_context(), bare.as_path()).expect("locate");
    assert_eq!(location.common_directory, bare);
    assert_eq!(location.configured, Some(bare.join("custom-hooks")));
    remove(root.as_path());
}

/// A directory with no hooks ends with status 0 and prints only the line that says Git's fsmonitor is off.
#[test]
fn a_repository_without_traditional_hooks_exits_zero_silently() {
    let root: PathBuf = fixture("doctor-clean");
    let repo: PathBuf = repository(root.as_path(), "repo");
    executable(
        repo.join(".git/hooks/pre-commit.sample").as_path(),
        b"#!/bin/sh\n",
    );
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(
        (code, stdout.as_str(), stderr.as_str()),
        (
            0,
            "",
            crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_fsmonitor::render_fsmonitor(&[]).as_str()
        )
    );
    remove(root.as_path());
}

/// A hook in the default directory ends with status 1 and is listed by path.
#[cfg(unix)]
#[test]
fn a_default_directory_hook_is_listed_with_status_one() {
    let root: PathBuf = fixture("doctor-default");
    let repo: PathBuf = repository(root.as_path(), "repo");
    executable(repo.join(".git/hooks/pre-commit").as_path(), b"#!/bin/sh\n");
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1);
    assert_eq!(
        stdout,
        format!("{}\n", repo.join(".git/hooks/pre-commit").display())
    );
    assert!(
        stderr.contains("never run through monochromatic-git-policy-cli"),
        "{stderr}"
    );
    remove(root.as_path());
}

/// Hooks in a configured directory and in the default one are all listed,
/// the default directory first.
#[cfg(unix)]
#[test]
fn hooks_in_both_directories_are_listed_default_first() {
    let root: PathBuf = fixture("doctor-both");
    let repo: PathBuf = repository(root.as_path(), "repo");
    executable(repo.join(".git/hooks/commit-msg").as_path(), b"#!/bin/sh\n");
    std::fs::create_dir(repo.join("custom")).expect("custom");
    executable(repo.join("custom/pre-commit").as_path(), b"#!/bin/sh\n");
    git(repo.as_path(), &["config", "core.hooksPath", "custom"]);
    let (code, stdout, _stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1);
    assert_eq!(
        stdout,
        format!(
            "{}\n{}\n",
            repo.join(".git/hooks/commit-msg").display(),
            repo.join("custom/pre-commit").display()
        )
    );
    remove(root.as_path());
}

/// Outside a repository the command reports the failure with status 2 and lists nothing.
#[test]
fn outside_a_repository_the_command_fails_with_status_two() {
    let root: PathBuf = fixture("doctor-outside");
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), root.as_path()));
    assert_eq!((code, stdout.as_str()), (2, ""));
    assert!(
        stderr.starts_with("git monochromatic-git-policy-cli doctor: "),
        "{stderr}"
    );
    remove(root.as_path());
}

/// Write the shim git-lfs writes for `name` into the default hooks directory.
#[cfg(unix)]
fn write_shim(
    repo: &Path,
    name: &str,
) -> PathBuf {
    let path: PathBuf = repo.join(".git/hooks").join(name);
    executable(path.as_path(), lfs_shim_text(name).as_bytes());
    return path;
}

/// The shim text is the one git-lfs 3.8.0 writes:
/// its first,
/// last and name-bearing lines.
#[test]
fn the_shim_text_carries_the_hook_name_and_ends_with_a_line_feed() {
    let text: String = lfs_shim_text("post-merge");
    assert!(
        text.starts_with(
            "#!/bin/sh\ncommand -v git-lfs >/dev/null 2>&1 || { printf >&2 \"\\n%s\\n\\n\" \"This repository is configured for Git LFS"
        ),
        "{text}"
    );
    assert!(
        text.contains("deleting the 'post-merge' file in the hooks directory"),
        "{text}"
    );
    assert!(text.ends_with("\ngit lfs post-merge \"$@\"\n"), "{text}");
    assert!(!text.contains("{{Command}}"));
}

/// Only shims alone end with status 0,
/// nothing on standard output,
/// and a report on standard error that says what is happening,
/// that it is normal,
/// and that nothing needs doing.
#[cfg(unix)]
#[test]
fn only_git_lfs_shims_exit_zero_with_the_explanation() {
    let root: PathBuf = fixture("doctor-shims-only");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let pre_push: PathBuf = write_shim(repo.as_path(), "pre-push");
    write_shim(repo.as_path(), "post-checkout");
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!((code, stdout.as_str()), (0, ""));
    for needle in [
        "the Git LFS shims, byte for byte, and nothing needs doing",
        pre_push.to_str().expect("UTF-8"),
        "writes these files again whenever it cleans a file in a Git that monochromatic-git-policy-cli did not start",
        "so they can come back after you delete them",
        "this is normal",
        "uploads the LFS objects itself before every push",
        "starts Git with traditional hooks off",
        "never run through monochromatic-git-policy-cli",
        "delete them or leave them",
        "/usr/bin/git",
    ] {
        assert!(stderr.contains(needle), "{needle}: {stderr}");
    }
    assert!(!stderr.contains("unsupported"), "{stderr}");
    remove(root.as_path());
}

/// A foreign hook beside the shims ends with status 1 and lists only the foreign hook on standard output;
///  the shims are explained apart.
#[cfg(unix)]
#[test]
fn a_foreign_hook_beside_shims_still_ends_with_status_one() {
    let root: PathBuf = fixture("doctor-shims-and-foreign");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let shim: PathBuf = write_shim(repo.as_path(), "post-commit");
    executable(repo.join(".git/hooks/pre-commit").as_path(), b"#!/bin/sh\n");
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1);
    assert_eq!(
        stdout,
        format!("{}\n", repo.join(".git/hooks/pre-commit").display())
    );
    assert!(
        stderr.contains("never run through monochromatic-git-policy-cli"),
        "{stderr}"
    );
    assert!(stderr.contains(shim.to_str().expect("UTF-8")), "{stderr}");
    assert!(stderr.contains("nothing needs doing"), "{stderr}");
    remove(root.as_path());
}

/// A shim that differs by one byte,
/// a shim under another hook's name,
/// a link,
/// and a missing final line feed are ordinary unsupported hooks.
#[cfg(unix)]
#[test]
fn a_modified_misnamed_or_linked_shim_is_an_unsupported_hook() {
    let root: PathBuf = fixture("doctor-shims-lookalikes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let hooks: PathBuf = repo.join(".git/hooks");
    let mut edited: String = lfs_shim_text("pre-push");
    edited.push('#');
    executable(hooks.join("pre-push").as_path(), edited.as_bytes());
    executable(
        hooks.join("post-commit").as_path(),
        lfs_shim_text("post-merge").as_bytes(),
    );
    let mut without_line_feed: String = lfs_shim_text("post-checkout");
    without_line_feed.pop();
    executable(
        hooks.join("post-checkout").as_path(),
        without_line_feed.as_bytes(),
    );
    executable(
        root.join("target-shim").as_path(),
        lfs_shim_text("post-merge").as_bytes(),
    );
    std::os::unix::fs::symlink(root.join("target-shim"), hooks.join("post-merge")).expect("link");
    executable(
        hooks.join("update").as_path(),
        lfs_shim_text("update").as_bytes(),
    );
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1);
    assert_eq!(stdout.lines().count(), 5, "{stdout}");
    assert!(
        !stderr.contains("the Git LFS shims, byte for byte"),
        "{stderr}"
    );
    remove(root.as_path());
}

/// Every one of the four names is recognized with its own text.
#[cfg(unix)]
/// What:
///  The report through its synchronous face and through the awaited one is the same report,
/// field for field.
/// Why:
///   The conversion must change no output:
/// the bridge is the only thing the synchronous face adds,
/// so a difference here is a change of behaviour and not of threading.
///  The hook listing,
/// the fsmonitor line and the configuration notes all come from Git,
/// so all three parts are compared.
#[test]
fn the_two_faces_of_the_report_agree() {
    let root: PathBuf = fixture("doctor-two-faces");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["config", "hook.review.event", "post-commit"],
    );
    git(repo.as_path(), &["config", "hook.review.command", "run it"]);
    executable(repo.join(".git/hooks/pre-commit").as_path(), b"#!/bin/sh\n");
    let context: GitContext = git_context();
    let here: (i32, String, String) = exit_parts(doctor_action(&context, repo.as_path()));
    let awaited: (i32, String, String) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        return exit_parts(
            doctor_action_with_section(&context, repo.as_path(), None, &no_filesystem_section)
                .await,
        );
    })
    .expect("the runtime");
    assert_eq!(here, awaited);
    assert_eq!(here.0, 1);
    remove(root.as_path());
}

/// What:
///  The synchronous face of the report,
/// asked from inside the runtime,
/// is refused and says so.
/// Why:
///   This is what the control above would pass without:
/// the awaited report could be green for a reason other than the conversion,
/// and the bridge's refusal must reach the caller as a doctor failure rather than a panic.
#[test]
fn the_synchronous_face_of_the_report_is_refused_from_inside_the_runtime() {
    let root: PathBuf = fixture("doctor-sync-refused");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    let refused: (i32, String, String) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        return exit_parts(doctor_action(&context, repo.as_path()));
    })
    .expect("the runtime");
    assert_eq!((refused.0, refused.1.as_str()), (2, ""));
    assert!(
        refused.2.starts_with(
            "git monochromatic-git-policy-cli doctor: the runtime could not be entered: "
        ) && refused.2.contains("inside itself"),
        "{}",
        refused.2
    );
    remove(root.as_path());
}

/// What:
///  The whole report is built by a task of the runtime it is awaited on,
/// and every Git question of it is put from that task.
/// Why:
///   Every Git step of the report entered the runtime for the pipes of a step that is ended at its ceiling,
/// and that entering is refused from inside the runtime,
/// so a task could not build the report at all.
/// This control can pass only when no step of the report calls the synchronous face,
/// which is the whole of the conversion.
///  The in-process readers are switched off,
/// because one of them could answer a question of the report without any child,
/// and then the control would hold whatever face the step used.
#[test]
fn the_report_is_built_on_the_runtime_it_is_awaited_on() {
    let root: PathBuf = fixture("doctor-awaited");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let hook: PathBuf = repo.join(".git/hooks/pre-commit");
    executable(hook.as_path(), b"#!/bin/sh\n");
    let mut context: GitContext = git_context();
    context
        .overlay
        .extend(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off());
    let (code, stdout, stderr) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        return exit_parts(
            doctor_action_with_section(&context, repo.as_path(), None, &no_filesystem_section)
                .await,
        );
    })
    .expect("the runtime");
    assert_eq!(code, 1, "{stderr}");
    assert_eq!(stdout, format!("{}\n", hook.display()));
    assert!(
        stderr.contains("never run through monochromatic-git-policy-cli"),
        "{stderr}"
    );
    remove(root.as_path());
}

#[test]
fn each_of_the_four_shims_is_recognized() {
    let root: PathBuf = fixture("doctor-shims-all");
    let repo: PathBuf = repository(root.as_path(), "repo");
    for name in ["pre-push", "post-checkout", "post-commit", "post-merge"] {
        assert!(
            is_lfs_shim(write_shim(repo.as_path(), name).as_path()).expect("the shim is readable"),
            "{name}"
        );
    }
    let (code, stdout, _stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!((code, stdout.as_str()), (0, ""));
    remove(root.as_path());
}

/// The file a fixture's own Git takes while its automatic maintenance runs,
/// named as the listing below names it:
/// the object database's `maintenance` with the lock API's `.lock` after it
/// (`builtin/gc.c:1398` and `:1401`).
///
/// Why:
///  Every `git commit` ends by starting `git maintenance run --auto` detached,
/// and that run takes this lock before it decides whether a task is due and removes it as it ends
///  (`builtin/gc.c:1434`;
/// `builtin/commit.c`'s `run_auto_maintenance`;
/// `run-command.c`'s `prepare_auto_maintenance`),
/// so a fixture's Git directory holds the file for milliseconds after the fixture was made,
/// and no command under test wrote it
/// (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`).
const GITS_MAINTENANCE_LOCK: &str = "objects/maintenance.lock";

/// How many times the plant below tries to take the lock a maintenance run takes.
/// Why:
///  The fixture's own run holds the file for a moment after its commit returns,
/// and a try that meets it has to wait for that run to end.
///  Measured 2026-11-30T09:20:41-05:00 over twenty commits:
/// the file was there when the commit returned in one of them and gone within 2 ms,
/// so fifty tries span 250 times the longest life measured,
/// one pause apart.
const LOCK_TAKING_TRIES: usize = 50;

/// The pause between two tries to take that lock.
/// Why:
///  A run that holds the file ends in milliseconds,
/// so a pause this short spends the wait on tries rather than on one sleep.
const LOCK_TAKING_PAUSE: std::time::Duration = std::time::Duration::from_millis(10);

/// Every name and every byte below `root`,
/// so a control can prove that a command changed nothing.
fn written_tree(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut pending: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
    while let Some((directory, prefix)) = pending.pop() {
        let listing = match std::fs::read_dir(directory.as_path()) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in listing.flatten() {
            let name: String = format!("{prefix}{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type().expect("the entry's type");
            if kind.is_dir() {
                found.push(format!("{name}/"));
                pending.push((entry.path(), format!("{name}/")));
                continue;
            }
            let content: Vec<u8> = std::fs::read(entry.path()).unwrap_or_default();
            let shim: String = format!("{name} {} bytes", content.len());
            found.push(shim);
        }
    }
    found.sort();
    return found;
}

/// What:
///  Take `<object database>/maintenance.lock` the way a maintenance run takes it,
///  `O_CREAT|O_EXCL`,
///  trying again while the fixture's own run holds it.
/// Why:
///   A fixture's commit starts a maintenance run and returns before that run takes its lock,
/// so a file written with `fs::write` could be removed by the run that held the path
///  (measured 2026-11-28 in `testing/fixture_repository_copy_tests.rs`).
///  A run that meets the file skips its work and leaves the file where it is
///  (measured 2026-11-30T09:20:47-05:00).
///  `git maintenance run --auto --no-quiet --no-detach` exited 0
///  and the file this round wrote was still there,
///  so a file this control took stands for as long as the control needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // while (tries--) { try { writeFileSync(lock, '', { flag: 'wx' }); return } catch (e) { if (e.code !== 'EEXIST') throw e; await sleep(pause) } }
/// ```
fn take_the_lock_a_maintenance_run_takes(lock: &Path) {
    let mut tries: usize = 0;
    while tries < LOCK_TAKING_TRIES {
        let taken = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(lock);
        match taken {
            Ok(file) => {
                drop(file);
                return;
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                std::thread::sleep(LOCK_TAKING_PAUSE);
            }
            Err(error) => panic!(
                "the lock a maintenance run takes at {}: {error}",
                lock.display()
            ),
        }
        tries += 1;
    }
    panic!(
        "the fixture's own maintenance run still held {} after {} tries of {:?}",
        lock.display(),
        LOCK_TAKING_TRIES,
        LOCK_TAKING_PAUSE
    );
}

/// What:
///  `doctor` changes nothing in the repository it reports on,
///  and it still reports the folder of saved copies an earlier release wrote under its earlier name.
/// Why:
///  The one command documented as changing nothing renamed an earlier release's folders and folded its log lines,
/// so a person who ran it to diagnose a read-only problem wrote to a Git directory they may not own
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 6).
/// The settling moved to the commands that own the directory;
/// the doctor reads whichever spelling stands there.
///  The listings below meet the one file in such a directory that no command of this test wrote:
/// the lock a maintenance run takes and gives up,
/// which the whole gate met once (issue 6351),
///  and the fixture is made with automatic maintenance off so that the only run that ever takes it
///  is the one this control plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = tree(common); doctor(); expect(tree(common)).toEqual(before); expect(stderr).toContain('discarded copies:');
/// ```
#[test]
fn the_doctor_changes_nothing_and_still_reports_an_earlier_releases_folder() {
    let root: PathBuf = fixture("doctor-changes-nothing");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    // A save and a log line an earlier release wrote under the earlier spelling, and a log line of the current spelling
    //  beside it, which settling would have folded into the earlier one.
    let save: PathBuf = common
        .join(crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER.earlier)
        .join("discarded")
        .join("2026-11-01T00-00-00");
    std::fs::create_dir_all(save.as_path()).expect("the earlier save directory");
    std::fs::write(save.join("f.txt"), b"a saved copy\n").expect("the copy");
    let earlier_log: PathBuf =
        common.join(crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DISCARD_AUDIT_LOG.earlier);
    std::fs::write(earlier_log.as_path(), b"a line an earlier release wrote\n")
        .expect("the earlier log");
    let current_log: PathBuf =
        common.join(crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DISCARD_AUDIT_LOG.current);
    std::fs::write(current_log.as_path(), b"a line this release wrote\n").expect("the current log");
    // The window the whole gate met once, met every time (issue 6351):
    // a maintenance run holds this file while it works and removes it as it ends.
    // The fixture's own Git starts no such run, so the one below is this control's,
    // and the listing taken while it stands proves that the listing really meets it.
    let lock: PathBuf = common.join(GITS_MAINTENANCE_LOCK);
    take_the_lock_a_maintenance_run_takes(lock.as_path());
    let listed_lock: String = format!("{GITS_MAINTENANCE_LOCK} 0 bytes");
    let while_the_lock_stood: Vec<String> = written_tree(common.as_path());
    assert!(
        while_the_lock_stood.contains(&listed_lock),
        "the listing met the lock a maintenance run takes: {while_the_lock_stood:?}"
    );
    // The run ends and gives the lock up, as Git's own run does before the doctor runs,
    // so the listing the doctor is compared against holds every name and every byte of the directory
    // and no lock for the comparison to excuse.
    std::fs::remove_file(lock.as_path())
        .expect("the maintenance run ends and takes its lock before the doctor runs");
    let before: Vec<String> = written_tree(common.as_path());
    assert!(
        !before.contains(&listed_lock),
        "the lock the run gave up is in no listing the doctor is compared against: {before:?}"
    );
    let (code, _stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 0, "nothing is a hook: {stderr}");
    assert!(
        stderr.contains("discarded copies:"),
        "the earlier release's folder is still reported: {stderr}"
    );
    assert!(
        stderr.contains(".git/cli-git/discarded"),
        "under the name it stands at: {stderr}"
    );
    assert_eq!(
        written_tree(common.as_path()),
        before,
        "doctor wrote nothing"
    );
    assert!(save.is_dir(), "the earlier folder is not renamed");
    remove(root.as_path());
}

/// What:
///  A `doctor` run inside a Git the wrapper started reports the hooks of the person's directories,
///  and never the wrapper's own hooks-off path.
/// Why:
///   The wrapper's switches travel into a child Git as command-scope configuration,
/// and a Git query that reads Git's answer sees them last,
/// so a run inside wrapper-started Git would scan `/dev/null/cli-git-no-hooks`,
/// list nothing,
/// and exit 0.
#[cfg(unix)]
#[test]
fn a_nested_doctor_lists_the_persons_hooks_and_not_the_wrappers() {
    let root: PathBuf = fixture("doctor-nested-hooks-path");
    let repo: PathBuf = repository(root.as_path(), "repo");
    executable(repo.join(".git/hooks/pre-commit").as_path(), b"#!/bin/sh\n");
    std::fs::create_dir(repo.join("custom")).expect("custom");
    executable(repo.join("custom/commit-msg").as_path(), b"#!/bin/sh\n");
    let mut context: GitContext = git_context();
    context.overlay.push((
        std::ffi::OsString::from("GIT_CONFIG_PARAMETERS"),
        std::ffi::OsString::from("'core.hookspath'='/dev/null/cli-git-no-hooks'"),
    ));
    // Without a configured hooks directory, the default one is still the one scanned.
    let (default_code, default_stdout, default_stderr) =
        exit_parts(doctor_action(&context, repo.as_path()));
    assert_eq!(default_code, 1, "{default_stderr}");
    assert_eq!(
        default_stdout,
        format!("{}\n", repo.join(".git/hooks/pre-commit").display()),
        "{default_stderr}"
    );
    // A configured one is read through the wrapper's own entry rather than replaced by it.
    git(repo.as_path(), &["config", "core.hooksPath", "custom"]);
    let (code, stdout, stderr) = exit_parts(doctor_action(&context, repo.as_path()));
    assert_eq!(code, 1, "{stderr}");
    assert_eq!(
        stdout,
        format!(
            "{}\n{}\n",
            repo.join(".git/hooks/pre-commit").display(),
            repo.join("custom/commit-msg").display()
        ),
        "{stderr}"
    );
    remove(root.as_path());
}

///  A newline inside a path is part of that path,
/// never the end of one answer;
/// the repository Git selected is the one examined.
/// Why:
///  The answers were read as lines,
/// so a newline in the selected repository's own name ended the answer early and the doctor scanned,
/// and renamed state in,
/// an unrelated directory beside it (`STB`).
#[cfg(unix)]
#[test]
fn a_newline_in_a_path_is_no_separator() {
    let root: PathBuf = fixture("doctor-newline");
    let decoy: PathBuf = root.join("newline-decoy");
    std::fs::create_dir_all(decoy.join("hooks")).expect("decoy hooks");
    executable(decoy.join("hooks/pre-commit").as_path(), b"#!/bin/sh\n");
    std::fs::create_dir_all(decoy.join("cli-git")).expect("decoy kept folder");
    std::fs::write(
        decoy.join("cli-git/do-not-move.txt"),
        b"unrelated-content\n",
    )
    .expect("decoy file");
    let repo: PathBuf = root.join("newline-decoy\nactual");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let context: GitContext = git_context();
    let location: HooksLocation = located(&context, repo.as_path()).expect("locate");
    assert_eq!(location.common_directory, repo.join(".git"));
    let (code, stdout, _stderr) = exit_parts(doctor_action(&context, repo.as_path()));
    assert_eq!((code, stdout.as_str()), (0, ""));
    assert!(
        decoy.join("cli-git/do-not-move.txt").exists(),
        "the unrelated directory keeps its folder"
    );
    assert!(
        !decoy.join("monochromatic-git-policy-cli").exists(),
        "the unrelated directory was renamed"
    );
    remove(root.as_path());
}

/// What:
///  A hook that is gone between the listing and the look is not a hook now,
///  and one vanished name does not cost the whole report.
/// Why:
///   The person deletes a hook in another terminal,
/// a script reinstalls the hooks,
/// or a `git-lfs` upgrade rewrites the directory,
/// and `doctor` is the report a person reads after a commit warning:
/// a scan that ended at the first vanished name would list none of the hooks it did look at.
#[cfg(unix)]
#[test]
fn a_hook_that_vanished_between_the_listing_and_the_look_is_skipped() {
    let root: PathBuf = fixture("doctor-vanished-hook");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let hooks: PathBuf = repo.join(".git/hooks");
    executable(hooks.join("pre-commit").as_path(), b"#!/bin/sh\n");
    executable(hooks.join("update").as_path(), b"#!/bin/sh\n");
    // The listing the scan works from, taken before the directory changes under it.
    let listed: Vec<std::fs::DirEntry> = std::fs::read_dir(&hooks)
        .expect("read the hooks directory")
        .flatten()
        .collect();
    std::fs::remove_file(hooks.join("update")).expect("the other terminal deletes it");
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in &listed {
        if is_hook_entry(entry.path().as_path())
            .expect("a vanished entry is not a failure to examine the directory")
        {
            found.push(entry.path());
        }
    }
    found.sort();
    assert_eq!(names(found.as_slice()), vec!["pre-commit"]);
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(
        code, 1,
        "the hooks that are there are still listed: {stderr}"
    );
    assert_eq!(stdout, format!("{}\n", hooks.join("pre-commit").display()));
    remove(root.as_path());
}

/// What:
///  `doctor` reports no configured hook and exits 0 when the author switched every event of it off,
///  and still lists the one that has an event switched on.
/// Why:
///   A script that gates on `doctor`'s status must not fail for keys that ask for nothing:
/// `hook.<event>.enabled=false` is Git's own switch for every hook of that event.
#[test]
fn a_hook_of_an_event_the_author_switched_off_is_not_reported() {
    let root: PathBuf = fixture("doctor-event-disabled");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["config", "hook.control.event", "pre-commit"],
    );
    git(
        repo.as_path(),
        &["config", "hook.control.command", "run it"],
    );
    git(
        repo.as_path(),
        &["config", "hook.pre-commit.enabled", "false"],
    );
    let (off_code, off_stdout, off_stderr) =
        exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!((off_code, off_stdout.as_str()), (0, ""), "{off_stderr}");
    assert!(!off_stderr.contains("hook.control"), "{off_stderr}");
    // The same hook with its event switched on is reported.
    git(
        repo.as_path(),
        &["config", "hook.pre-commit.enabled", "true"],
    );
    let (on_code, on_stdout, on_stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(on_code, 1, "{on_stderr}");
    assert_eq!(on_stdout, "hook.control (events: pre-commit)\n");
    remove(root.as_path());
}

///  A `core.hooksPath` whose bytes are not UTF-8 names a directory Git runs,
/// and the doctor reads it byte for byte.
/// Why:
///  A pathname is a byte string;
/// the answer was decoded as UTF-8 and a valid pathname was refused as an error,
///  although Git runs a hook there.
#[cfg(unix)]
#[test]
fn a_hooks_path_that_is_not_utf8_is_read_as_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::tests::a_hooks_path_that_is_not_utf8_is_read_as_bytes",
    ) {
        return;
    }
    use std::ffi::{
        OsStr,
        OsString,
    };
    use std::os::unix::ffi::OsStrExt as _;
    let root: PathBuf = fixture("doctor-non-utf8");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let hooks: PathBuf = root.join(OsString::from(OsStr::from_bytes(b"hooks-\xff")));
    std::fs::create_dir(hooks.as_path()).expect("hooks");
    executable(hooks.join("pre-commit").as_path(), b"#!/bin/sh\n");
    git(
        repo.as_path(),
        &[
            OsStr::new("config"),
            OsStr::new("core.hooksPath"),
            hooks.as_os_str(),
        ],
    );
    let location: HooksLocation = located(&git_context(), repo.as_path()).expect("locate");
    assert_eq!(location.configured, Some(hooks.clone()));
    let (code, stdout, _stderr) = exit_bytes_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(
        code,
        1,
        "the hook is found: {:?}",
        String::from_utf8_lossy(stdout.as_slice())
    );
    // The report names the inspected pathname by its own bytes, which is the whole of this control: the lossy spelling
    //  names a directory that does not exist here.
    assert_eq!(
        stdout,
        [hooks.as_os_str().as_bytes(), b"/pre-commit\n".as_slice()].concat()
    );
    remove(root.as_path());
}

/// What:
///  A report reads the names an earlier release kept,
/// and moves none of them.
/// Why:
///  The command's contract says it changes nothing (`SPEC.md`,
/// section Doctor),
/// and a check that moves what it inspects can hide the state it was asked about.
///  The saved copies are read through the folder that exists,
/// so the earlier name is still reported.
#[test]
fn the_report_moves_none_of_the_names_it_reads() {
    let root: PathBuf = fixture("doctor-read-only");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let earlier: PathBuf = repo.join(".git/cli-git");
    let save: PathBuf = earlier.join("discarded/2026-11-02T19-33-20");
    std::fs::create_dir_all(save.as_path()).expect("earlier kept folder");
    std::fs::write(save.join("copy.txt"), b"saved-content\n").expect("kept copy");
    std::fs::write(earlier.join("kept.txt"), b"saved-content\n").expect("kept file");
    let (code, _stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 0, "{stderr}");
    assert!(
        earlier.join("kept.txt").exists(),
        "the report moved a folder it was only reading: {stderr}"
    );
    assert!(
        save.join("copy.txt").exists(),
        "a saved copy stays where it is"
    );
    assert!(
        !repo.join(".git/monochromatic-git-policy-cli").exists(),
        "the report wrote the current name"
    );
    assert!(
        stderr.contains("discarded copies:"),
        "the saved copies are still reported: {stderr}"
    );
    remove(root.as_path());
}

/// A listing that never answers,
/// as a directory on a mount whose server stopped answering does not.
///
/// The thread parks,
/// so it spends no processor time while it waits:
/// this is a stall,
/// not a load.
fn stalled_listing(_directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    loop {
        std::thread::park();
    }
}

/// What:
///  A directory listing that never answers ends at the ceiling as an error,
/// never as an empty directory.
/// Why:
///  A mount whose server stopped answering holds `readdir` and `lstat` in the kernel with no end,
/// and the owner's rule is "nothing should ever wait forever or indefinitely".
/// Silence would read as "no hooks here",
/// which is the one answer a report must not give when it could not look.
#[test]
fn a_stalled_directory_listing_gives_up_at_its_ceiling() {
    let root: PathBuf = fixture("doctor-stalled-listing");
    let named: PathBuf = root.clone();
    let (done, finished) = std::sync::mpsc::channel::<std::io::Result<Vec<PathBuf>>>();
    let worker = std::thread::spawn(move || {
        let outcome: std::io::Result<Vec<PathBuf>> = scan_hooks_directory_with(
            stalled_listing,
            std::time::Duration::from_millis(50),
            named.as_path(),
        );
        let _sent = done.send(outcome);
    });
    // The worker is left behind on purpose: a read that never answers has no end, and the test process ends it.
    let answered: Result<std::io::Result<Vec<PathBuf>>, _> =
        finished.recv_timeout(std::time::Duration::from_secs(10));
    let _abandoned = worker;
    let outcome: std::io::Result<Vec<PathBuf>> = answered.unwrap_or_else(|_| { panic!("the listing never returned, so a directory on a mount that stopped answering holds the report forever") });
    let error: std::io::Error =
        outcome.expect_err("a listing that gives no answer is an error, never an empty directory");
    assert_eq!(error.kind(), ErrorKind::TimedOut, "{error}");
    remove(root.as_path());
}

/// What:
///  A `core.hooksPath` value that holds a line break is one directory,
/// and doctor scans the hooks in it.
/// Why:
///   Git reports every value of the key NUL-delimited,
/// so splitting the listing on line breaks turned one configured
///  directory into two values and scanned a directory the person never named.
#[cfg(unix)]
#[test]
fn a_hooks_path_that_holds_a_line_break_is_scanned_where_it_points() {
    let root: PathBuf = fixture("doctor-hooks-path-line-break");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let directory: PathBuf = repo.join("custom\nhooks");
    std::fs::create_dir(directory.as_path()).expect("configured directory");
    executable(directory.join("pre-commit").as_path(), b"#!/bin/sh\n");
    git(
        repo.as_path(),
        &["config", "core.hooksPath", "custom\nhooks"],
    );
    let location: HooksLocation = located(&git_context(), repo.as_path()).expect("locate");
    assert_eq!(
        location.configured,
        Some(directory.clone()),
        "one configured value, not two"
    );
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1, "the executable hook is found: {stdout}{stderr}");
    assert_eq!(
        stdout,
        format!("{}\n", directory.join("pre-commit").display())
    );
    remove(root.as_path());
}

///  A `core.hooksPath` of `redirect/../hooks`,
/// where `redirect` is a symbolic link,
/// scans the directory Git runs hooks in.
/// Why:
///  A lexical rewrite removes the component before `..` without asking the file system,
/// while the kernel resolves `redirect` first:
/// Git ran the hook and the doctor listed nothing (`SPEC.md`,
/// section Doctor,
///  "the directory it names").
#[cfg(unix)]
#[test]
fn a_dot_dot_after_a_symlink_scans_the_directory_git_runs() {
    let root: PathBuf = fixture("doctor-symlink-parent");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let external: PathBuf = root.join("external");
    std::fs::create_dir_all(external.join("child")).expect("the redirect's target");
    std::fs::create_dir_all(external.join("hooks")).expect("the hooks directory Git reads");
    executable(
        external.join("hooks/pre-commit").as_path(),
        b"#!/bin/sh\necho HOOK-RAN >&2\n",
    );
    std::os::unix::fs::symlink(external.join("child"), repo.join("redirect"))
        .expect("the redirect");
    git(
        repo.as_path(),
        &["config", "core.hooksPath", "redirect/../hooks"],
    );
    let (code, stdout, _stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1, "the hook Git runs is listed: {stdout}");
    assert!(stdout.contains("hooks/pre-commit"), "{stdout}");
    assert!(stdout.trim_end().ends_with("hooks/pre-commit"), "{stdout}");
    // The file the report names is the file Git runs, resolved by the file system and not by the spelling.
    let reported: PathBuf = PathBuf::from(stdout.trim_end());
    assert_eq!(
        std::fs::canonicalize(reported).expect("the reported hook exists"),
        std::fs::canonicalize(external.join("hooks/pre-commit")).expect("the ran hook exists")
    );
    remove(root.as_path());
}

/// What:
///  A later value still decides,
/// and the value the wrapper supplied is still not the person's.
/// Why:
///   The listing is read for its values,
/// not for its line breaks,
/// so a value holding a line break,
/// one of the wrapper's own paths and an empty value all have to be told apart.
#[cfg(unix)]
#[test]
fn every_value_of_the_hooks_path_is_told_apart_from_the_one_before_it() {
    let root: PathBuf = fixture("doctor-hooks-path-values");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let directory: PathBuf = repo.join("odd\nhooks");
    std::fs::create_dir(directory.as_path()).expect("configured directory");
    executable(directory.join("pre-commit").as_path(), b"#!/bin/sh\n");
    // The wrapper's own transaction directory is one of its values and never the person's.
    let wrapper: String = format!(
        "{}/monochromatic-git-policy-cli/shadow/0123abcd-0000-4000-8000-000000000000/no-hooks",
        repo.join(".git").display()
    );
    git(
        repo.as_path(),
        &["config", "--add", "core.hooksPath", wrapper.as_str()],
    );
    git(
        repo.as_path(),
        &["config", "--add", "core.hooksPath", "odd\nhooks"],
    );
    let location: HooksLocation = located(&git_context(), repo.as_path()).expect("locate");
    assert_eq!(
        location.configured,
        Some(directory.clone()),
        "the last value that is not the wrapper's is the person's"
    );
    // An empty last value is the person's own reset and names no directory.
    git(repo.as_path(), &["config", "--add", "core.hooksPath", ""]);
    let reset: HooksLocation = located(&git_context(), repo.as_path()).expect("locate");
    assert_eq!(reset.configured, None, "an empty value is no directory");
    remove(root.as_path());
}

///  The checkout the section reports on is the one Git names,
/// and its layout is Git's answer about which worktree the command runs in.
/// Why:
///  The section used to read the directory above the common Git directory,
/// which is a metadata directory when a
///  repository keeps its Git directory elsewhere and a bare repository's parent when it keeps none;
/// both were measured and named as places to migrate.
#[test]
fn the_checkout_is_the_one_git_names_and_its_layout_is_gits_answer() {
    let root: PathBuf = fixture("doctor-checkout-identity");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            linked.to_str().expect("UTF-8"),
        ],
    );
    let context: GitContext = git_context();
    let reported = |cwd: &Path| -> (Option<PathBuf>, CheckoutLayout) {
        let location: HooksLocation = located(&context, cwd).expect("locate");
        return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(checkout_of(
            &context, cwd, &location,
        ))
        .expect("the runtime");
    };
    assert_eq!(
        reported(repo.as_path()),
        (Some(repo.clone()), CheckoutLayout::Main)
    );
    assert_eq!(
        reported(linked.as_path()),
        (Some(linked.clone()), CheckoutLayout::Linked)
    );
    remove(root.as_path());
}

/// A bare repository has no checkout at all,
/// and a repository whose Git directory lives elsewhere is reported on its worktree,
/// which is what Git answers and no directory name is.
#[test]
fn a_bare_repository_has_no_checkout_and_a_separate_git_directory_keeps_its_worktree() {
    use std::ffi::OsStr;
    let root: PathBuf = fixture("doctor-checkout-layouts");
    let bare: PathBuf = root.join("bare-parent");
    std::fs::create_dir_all(bare.join(".git")).expect("bare Git directory");
    git(
        bare.join(".git").as_path(),
        &["init", "--quiet", "--bare", "--initial-branch=main"],
    );
    let worktree: PathBuf = root.join("real-worktree");
    let metadata: PathBuf = root.join("metadata");
    std::fs::create_dir(worktree.as_path()).expect("worktree directory");
    std::fs::create_dir(metadata.as_path()).expect("metadata directory");
    git(
        worktree.as_path(),
        &[
            OsStr::new("init"),
            OsStr::new("--quiet"),
            OsStr::new(format!("--separate-git-dir={}", metadata.join(".git").display()).as_str()),
        ],
    );
    let context: GitContext = git_context();
    let reported = |cwd: &Path| -> (Option<PathBuf>, CheckoutLayout) {
        let location: HooksLocation = located(&context, cwd).expect("locate");
        return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(checkout_of(
            &context, cwd, &location,
        ))
        .expect("the runtime");
    };
    assert_eq!(
        reported(bare.join(".git").as_path()),
        (None, CheckoutLayout::Main)
    );
    assert_eq!(
        reported(worktree.as_path()),
        (Some(worktree.clone()), CheckoutLayout::Main)
    );
    remove(root.as_path());
}

/// A pathname resolution that never answers,
/// as one on a hard-mounted network file system whose server stopped answering does not.
///
/// The thread parks,
/// so it spends no processor time while it waits:
/// this is a stall,
/// not a load.
fn stalled_identity(_path: &Path) -> Option<PathBuf> {
    loop {
        std::thread::park();
    }
}

/// What:
///  A configured `core.hooksPath` is kept when deciding whether it is the default directory never answers.
/// Why:
///  Deciding that resolved both spellings before any ceiling started,
/// and pathname resolution waits in the kernel on a mount whose server has stopped,
/// so the doctor waited with no end before it ever scanned.
/// The configured directory is scanned when the answer does not come:
/// a directory looked at twice costs a duplicate line,
/// and a directory Git runs hooks in that was never looked at costs the finding.
#[test]
fn a_directory_identity_that_never_answers_keeps_the_configured_directory() {
    let location: HooksLocation = HooksLocation {
        common_directory: PathBuf::from("/repo/.git"),
        git_directory: PathBuf::from("/repo/.git"),
        configured: Some(PathBuf::from("/mnt/gone/custom-hooks")),
    };
    let (done, finished) = std::sync::mpsc::channel::<Vec<PathBuf>>();
    let worker = std::thread::spawn(move || {
        let directories: Vec<PathBuf> = hook_directories_with(
            stalled_identity,
            std::time::Duration::from_millis(50),
            &location,
        );
        let _sent = done.send(directories);
    });
    // The worker is left behind on purpose: a resolution that never answers has no end, and the test process ends it.
    let answered: Result<Vec<PathBuf>, _> =
        finished.recv_timeout(std::time::Duration::from_secs(10));
    let _abandoned = worker;
    let directories: Vec<PathBuf> = answered.unwrap_or_else(|_| {
        panic!("the identity check never returned, so pathname resolution on a stopped mount holds the doctor before its scan")
    });
    assert_eq!(
        directories,
        vec![
            PathBuf::from("/repo/.git/hooks"),
            PathBuf::from("/mnt/gone/custom-hooks")
        ],
        "the configured directory is scanned when its identity is unknown"
    );
}

/// What:
///  The doctor's report carries the saved copies of both data folders,
/// including when the current folder holds none.
/// Why:
///  The report reads without moving anything,
/// so a repository that holds both folder names keeps the earlier one's copies where they are;
/// a report that named only the current folder hid a person's recoverable data from
///  the person who asked what is there.
#[test]
fn the_doctor_reports_the_saved_copies_of_both_folders() {
    let root: PathBuf = fixture("doctor-discarded-both");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let save: PathBuf = repo.join(".git/cli-git/discarded/2026-11-02T19-33-20");
    std::fs::create_dir_all(save.as_path()).expect("the earlier save");
    std::fs::write(save.join("copy.txt"), b"saved-content\n").expect("the kept copy");
    // The current folder exists and holds no saved copy, which is the state that hid the older one.
    std::fs::create_dir_all(repo.join(".git/monochromatic-git-policy-cli").as_path())
        .expect("the current folder");
    let (code, _stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 0, "{stderr}");
    assert!(
        stderr.contains("discarded copies:"),
        "the saved copies are reported: {stderr}"
    );
    // The block names the folder it read and the oldest save inside it by its name.
    assert!(
        stderr.contains(
            save.parent()
                .expect("folder")
                .display()
                .to_string()
                .as_str()
        ),
        "the earlier folder is named: {stderr}"
    );
    assert!(
        stderr.contains(
            save.file_name()
                .expect("save name")
                .to_string_lossy()
                .as_ref()
        ),
        "the kept save is named: {stderr}"
    );
    assert!(save.join("copy.txt").exists(), "the copy stays where it is");
    remove(root.as_path());
}

/// What:
///  A hook whose pathname is not UTF-8 is named by its own bytes,
/// never by the pathname its lossy spelling names.
/// Why:
///  `Path::display()` replaces each byte that is not UTF-8 with U+FFFD,
/// and a directory whose name is exactly that replacement is a different directory:
/// the report named a hook in an unrelated folder,
/// and a person who deleted what it named would delete somebody else's script.
#[cfg(unix)]
#[test]
fn a_hook_whose_path_is_not_utf8_is_named_by_its_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::tests::a_hook_whose_path_is_not_utf8_is_named_by_its_bytes",
    ) {
        return;
    }
    use std::ffi::{
        OsStr,
        OsString,
    };
    use std::os::unix::ffi::OsStrExt as _;
    let root: PathBuf = fixture("doctor-non-utf8-exact");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let inspected: PathBuf = root.join(OsString::from(OsStr::from_bytes(b"hooks-\xff")));
    let replacement: PathBuf = root.join(OsString::from(OsStr::from_bytes(b"hooks-\xef\xbf\xbd")));
    for directory in [inspected.as_path(), replacement.as_path()] {
        std::fs::create_dir_all(directory).expect("hooks directory");
        executable(directory.join("pre-commit").as_path(), b"#!/bin/sh\n");
    }
    git(
        repo.as_path(),
        &[
            OsStr::new("config"),
            OsStr::new("core.hooksPath"),
            inspected.as_os_str(),
        ],
    );
    let (code, stdout, _stderr) = exit_bytes_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!(code, 1);
    assert_eq!(
        stdout,
        [
            inspected.as_os_str().as_bytes(),
            b"/pre-commit\n".as_slice()
        ]
        .concat(),
        "the inspected hook is named by its own bytes"
    );
    assert_ne!(
        stdout,
        [
            replacement.as_os_str().as_bytes(),
            b"/pre-commit\n".as_slice()
        ]
        .concat(),
        "the lossy spelling names another directory"
    );
    remove(root.as_path());
}

/// What:
///  A Git LFS shim in a directory whose name is not UTF-8 is explained by the bytes of its pathname,
///  never by the lossy spelling of them.
/// Why:
///  The shims are explained on standard error,
/// and that explanation names each shim's file,
///  which is a pathname:
/// `Path::display()` replaces each byte that is not UTF-8 with U+FFFD,
///  and a directory whose name is exactly that replacement is another directory,
/// so a text explanation named a shim nothing had inspected.
///  The list of other hooks on standard output already keeps its bytes
///  (`the_doctor_report_of_your_setup/checking_that_your_setup_works/doctor_hook_entries.rs`,
/// `render_hooks`);
/// this is the same rule for the second stream.
#[cfg(unix)]
#[test]
fn a_shim_whose_path_is_not_utf8_is_explained_by_its_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::tests::a_shim_whose_path_is_not_utf8_is_explained_by_its_bytes",
    ) {
        return;
    }
    use std::ffi::{
        OsStr,
        OsString,
    };
    use std::os::unix::ffi::OsStrExt as _;
    let root: PathBuf = fixture("doctor-shims-non-utf8");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let inspected: PathBuf = root.join(OsString::from(OsStr::from_bytes(b"hooks-\xff")));
    let replacement: PathBuf = root.join(OsString::from(OsStr::from_bytes(b"hooks-\xef\xbf\xbd")));
    for directory in [inspected.as_path(), replacement.as_path()] {
        std::fs::create_dir_all(directory).expect("hooks directory");
        executable(
            directory.join("pre-push").as_path(),
            lfs_shim_text("pre-push").as_bytes(),
        );
    }
    git(
        repo.as_path(),
        &[
            OsStr::new("config"),
            OsStr::new("core.hooksPath"),
            inspected.as_os_str(),
        ],
    );
    let (code, stdout, stderr) = exit_bytes_parts(doctor_action(&git_context(), repo.as_path()));
    let named: Vec<u8> = [inspected.as_os_str().as_bytes(), b"/pre-push".as_slice()].concat();
    let lossy: Vec<u8> = [replacement.as_os_str().as_bytes(), b"/pre-push".as_slice()].concat();
    let said = |needle: &[u8]| -> bool {
        return stderr
            .windows(needle.len())
            .any(|window| return window == needle);
    };
    assert_eq!(
        code,
        0,
        "a repository that holds only shims exits 0: {}",
        String::from_utf8_lossy(stderr.as_slice())
    );
    assert_eq!(
        stdout,
        Vec::<u8>::new(),
        "nothing is listed on standard output"
    );
    assert!(
        said(named.as_slice()),
        "the inspected shim is named by its own bytes: {}",
        String::from_utf8_lossy(stderr.as_slice())
    );
    assert!(
        !said(lossy.as_slice()),
        "the lossy spelling names another directory: {}",
        String::from_utf8_lossy(stderr.as_slice())
    );
    remove(root.as_path());
}

/// What:
///  The route's section lands on standard error after the filesystem section,
///  with one line per check and the sentence for the clone group this build gathers nothing for,
///  and the exit status and standard output do not move.
/// Why:
///  Plan step 18 wires the checks into this command,
///  so the section is the doctor's own text on the stream its other sections use,
///  and a control over a fixture's facts proves the whole path from the
///  gathered value to the line a person reads without this machine's `/dev/zfs`,
///  store or `/run` folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sections = { filesystem: () => 'filesystem text\n', route: () => theRouteSection(gathered) };
/// expect(stderr).toBe('filesystem text\n' + theRouteSection(gathered));
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_route_section_prints_after_the_filesystem_section_and_leaves_the_exit_status_alone() {
    let root: PathBuf = fixture("doctor-route-section");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    // What:     one gathered value built from the fixture's facts, with the clone group the way this build's gather leaves it.
    // Why:      The route section reads a gathered value, so a control hands it facts rather than this machine's reads.
    let mut route = crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts::healthy_route_facts();
    route.clones = Vec::new();
    // What:     `MachineRouteFacts` holds those facts and no unknown, as a machine at the design's state answers.
    // Why:      It is the value `gather_the_machine_route_facts` answers, and the one the live section takes.
    let gathered = crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::MachineRouteFacts {
        route,
        unread: Vec::new(),
        empty_inventory: false,
        sweep_progress: Vec::new(),
        clone_listing: Vec::new(),
        needing_nobody: Default::default(),
    };
    // What:     `the_route_section` is the text `doctor` prints for that value.
    // Why:      The control compares the whole standard error with the two sections' own text.
    let route_text: String = crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_route_section(&gathered);
    // What:     `filesystem_text` stands for the section every other part of the report appends before this one.
    // Why:      The order of the two sections is what a person reads, and this control pins it.
    let filesystem_text: String = format!(
        "git monochromatic-git-policy-cli doctor: filesystem: {} is on a btrfs subvolume.\n",
        control_home("user", "fixture")
    );
    // What:     the two section functions, bound to names so the struct below borrows values that outlive it.
    // Why:      Each is a closure the report calls with the checkout it named, and this control supplies both texts itself.
    let filesystem_section =
        |_: &CheckoutViewpoint<'_>| -> String { return filesystem_text.clone() };
    let route_section = |_: &CheckoutViewpoint<'_>| -> String {
        // The system bus client needs its own bounded wait when the checkout
        // is encrypted. Exercise that wait where doctor reads the route.
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(std::future::ready(()))
            .expect("the route must be able to wait for the service manager");
        return route_text.clone();
    };
    // What:     `TheDoctorsSections` holds the two sections the report appends last and the records section, which this
    //           fixture's Git directory owes nothing to.
    // Why:      It is the value the executable hands the report, so the control takes the same path a real run does.
    let sections = TheDoctorsSections {
        filesystem: &filesystem_section,
        route: &route_section,
        owed_index_records: &no_owed_index_records_section,
        failed_work: &no_failed_work_section,
        worktree_place: &no_worktree_place_section,
        another_home_service: &no_another_home_service_section,
    };
    let finished: Finished =
        doctor_action_with_sections(&context, repo.as_path(), None, sections, None);
    let (code, stdout, stderr) = exit_parts(finished);
    assert_eq!((code, stdout.as_str()), (0, ""));
    assert!(stderr.contains(filesystem_text.as_str()), "{stderr}");
    assert!(stderr.contains(route_text.as_str()), "{stderr}");
    // What:     the index of the filesystem section's first word and of the route's marker, so the order reads.
    // Why:      A section printed before the other would put a person's filesystem facts after the route's lines.
    let filesystem_at: usize = stderr
        .find(filesystem_text.as_str())
        .expect("the filesystem section");
    let route_at: usize = stderr
        .find(crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::ROUTE_SECTION_MARKER)
        .expect("the route's marker");
    assert!(filesystem_at < route_at, "{stderr}");
    // The route's text is the section's own, so every check line a person reads is the one the checks answered.
    assert!(
        !stderr.contains("zfs: clone-state: "),
        "this build gathers no clone: {stderr}"
    );
    // What:     the whole standard error, in one block a reader of a run's log finds by its first word.
    // Why:      A run with the output kept shows the lines a person reads, which is what a report quotes; a captured run drops it.
    println!("DOCTOR-REPORT-SHOWN:\n{stderr}");
    remove(root.as_path());
}

/// What:
///  The route's section is printed where this checkout is one the ZFS clone route can serve,
///  and left out whole where it is not.
/// Why:
///  The route's checks describe one machine's datasets,
///  store and handler,
///  and a person on a checkout the route does not serve would read a page about a route nothing there uses,
///  while a machine that serves the route must not lose the lines the runbook reads before a reboot.
///  The verdict and the gather are parameters here,
///  so this control neither reads this machine's `/dev/zfs` nor depends on the file system its fixtures are made on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(hostRouteSectionWith(() => routeText, false)).toBe('');
/// expect(hostRouteSectionWith(() => routeText, true)).toBe(routeText);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_route_section_is_printed_only_where_the_route_can_serve_the_checkout() {
    use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_route_section_with;
    let section: String =
        String::from("git monochromatic-git-policy-cli doctor: zfs route: one line\n");
    assert_eq!(
        host_route_section_with(&|| return section.clone(), false),
        String::new(),
        "a checkout the route cannot serve reads no line about it"
    );
    assert_eq!(
        host_route_section_with(&|| return section.clone(), true),
        section,
        "a checkout the route serves ends with its checks"
    );
}

/// What:
///  A record of an owed index update that names a checkout which is not there any more is named by the report,
///  the exit status stays 0,
///  and the record is left byte for byte where it was.
/// Why:
///  Nothing settles such a record,
///  so the person who asks what stands on disk would never learn it exists:
///  the report is the one place it is named,
///  and a report that removed it would discard the only statement of what that landing left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = owedOf(gone); write(record); const {code, stderr} = await doctor(repo); expect(stderr).toContain(`batch ${seq}`); expect(readFile(record).equals(before)).toBe(true);
/// ```
#[test]
fn a_stale_owed_index_record_is_named_by_the_report_and_kept() {
    let root: PathBuf = fixture("doctor-owed-record-named");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let seq: u64 = 7;
    // What: the record a checkout wrote before it moved, and the move itself.
    // Why:  A record is written under the Git directory it names, so a record of an earlier place is one the
    //       checkout carried into its new `.git` directory when it moved.
    let earlier: PathBuf = root.join("a-checkout-that-moved").join(".git");
    let owed: crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::Owed =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::Owed {
            seq,
            repository: root.join("a-checkout-that-moved"),
            git_dir: earlier.clone(),
            index: earlier.join("index"),
            reference: String::from("refs/heads/main"),
            old: String::from("the value the branch held before the landing"),
            new: String::from("the commit the landing published"),
            paths: vec![b"one.txt".to_vec()],
            derived: false,
            corrections: Vec::new(),
        };
    let written: PathBuf =
        crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&owed)
            .expect("the record stands where a landing writes one");
    let owed_folder: PathBuf =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::directory_of(
            git_dir.as_path(),
        );
    std::fs::create_dir_all(owed_folder.as_path())
        .expect("the owed folder of the checkout's new place");
    let record: PathBuf = owed_folder.join(written.file_name().expect("the record's own name"));
    std::fs::rename(written.as_path(), record.as_path())
        .expect("the checkout moved with its records");
    std::fs::remove_dir_all(root.join("a-checkout-that-moved")).expect("the earlier place is gone");
    let before: Vec<u8> = std::fs::read(record.as_path()).expect("the record");
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
            filesystem: &no_filesystem_section,
            route: &no_route_section,
            owed_index_records: &crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_owed_index_records_section,
            failed_work: &no_failed_work_section,
            worktree_place: &no_worktree_place_section,
            another_home_service: &no_another_home_service_section,
        };
    let (code, stdout, stderr) = exit_parts(doctor_action_with_sections(
        &git_context(),
        repo.as_path(),
        None,
        sections,
        None,
    ));
    assert_eq!((code, stdout.as_str()), (0, ""), "{stderr}");
    assert!(
        stderr.contains(
            format!("batch {seq} still holds the index update of refs/heads/main").as_str()
        ),
        "the batch and its branch are named: {stderr}"
    );
    assert!(
        stderr.contains(record.display().to_string().as_str()),
        "the record's own file is named: {stderr}"
    );
    assert!(
        stderr.contains("that Git directory is not there any more"),
        "the vanished checkout is named for what it is: {stderr}"
    );
    assert_eq!(
        std::fs::read(record.as_path()).expect("the record is still there"),
        before,
        "the report changes nothing of the record"
    );
    remove(root.as_path());
}

/// A short report counts how much is saved and keeps a problem with a saved copy.
#[test]
fn a_short_report_counts_the_saved_copies_and_keeps_their_problems() {
    let stated: String = format!(
        "git monochromatic-git-policy-cli doctor: discarded copies: /a holds 1 bytes in 1 copies from 1{}x.\n",
        crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_report::SAVED_COPIES_STATED
    );
    let problem: &str =
        "git monochromatic-git-policy-cli doctor: discarded copies: /a/b could not be read\n";
    let report: String = format!("{stated}{problem}");
    assert_eq!(super::count_the_saved_copies(report.clone(), None), report);
    let counted: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
    assert_eq!(
        super::count_the_saved_copies(report, Some(&counted)),
        problem
    );
    assert_eq!(
        counted.into_inner(),
        ["doctor: discarded copies: folders holding saves: 1"]
    );
}

/// What:
///  The doctor report prints one line for each kind of failed work record with its recent count and most frequent reason,
///  and does not list the records one by one.
/// Why:
///  A person asking what failed lately needs the count and the reason that repeated,
///  and a page of every record would grow with the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFailed(repo, relink1, 'first reason'); writeFailed(repo, relink2, 'first reason'); writeFailed(repo, relink3, 'other');
/// const {code, stderr} = await doctorWithFailedSection(repo); expect(stderr).toContain('failed work records: relink: 3 failed lately, most often because: first reason');
/// ```
#[test]
fn the_report_summarizes_failed_work_records_one_line_per_kind() {
    let root: PathBuf = fixture("doctor-failed-work");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let folder: PathBuf = state_directory(work.as_path(), FAILED);
    std::fs::create_dir_all(folder.as_path()).expect("the failed folder");
    let worktree: PathBuf = root.join("a-standing-worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    let mut ids: Vec<String> = Vec::new();
    for (oid, reason) in [
        (
            "1111111111111111111111111111111111111111",
            "the first reason",
        ),
        (
            "2222222222222222222222222222222222222222",
            "the first reason",
        ),
        ("3333333333333333333333333333333333333333", "another reason"),
    ] {
        let item: WorkItem = WorkItem {
            kind: WorkKind::Relink,
            repository: worktree.clone(),
            git_dir: git_dir.clone(),
            branch_ref: String::from("refs/monochromatic/relink"),
            oid: String::from(oid),
            parent: String::from("{}"),
            created: now_iso(),
            tries: 0,
            transport: false,
        };
        let id: String = item.id();
        std::fs::write(
            folder.join(id.as_str()).as_path(),
            item.encode_failed(reason, now_iso().as_str()),
        )
        .expect("the failed record");
        ids.push(id);
    }
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &no_filesystem_section,
        route: &no_route_section,
        owed_index_records: &no_owed_index_records_section,
        failed_work: &host_failed_work_section,
        worktree_place: &no_worktree_place_section,
        another_home_service: &no_another_home_service_section,
    };
    let (code, stdout, stderr) = exit_parts(doctor_action_with_sections(
        &git_context(),
        repo.as_path(),
        None,
        sections,
        None,
    ));
    assert_eq!((code, stdout.as_str()), (0, ""), "{stderr}");
    assert!(
        stderr.contains(
            "git monochromatic-git-policy-cli doctor: failed work records: relink: 3 failed lately, most often because: the first reason"
        ),
        "{stderr}"
    );
    for id in &ids {
        assert!(
            !stderr.contains(id.as_str()),
            "the records are not listed: {stderr}"
        );
    }
    remove(root.as_path());
}

/// What:
///  A kept worktree's record is named with the file and the reason,
///  and left in place.
/// Why:
///  A person asking the doctor why a finished worktree stayed must read the file and why,
///  and the doctor changes nothing.
#[test]
fn the_report_names_a_kept_worktrees_file_and_reason_without_taking_the_record() {
    let root: PathBuf = fixture("doctor-kept-worktree");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repo.join(".git");
    let worktree: PathBuf = root.join("kept-worktree");
    let why: &str = "it holds ignored files that /tmp/main does not hold with the same bytes (private.ignored), and nothing proves they are not yours";
    crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::record_kept_worktree(
        common.as_path(),
        worktree.as_path(),
        "feature",
        why,
    )
    .expect("the kept worktree record is written");
    let (code, stdout, stderr) = exit_parts(doctor_action(&git_context(), repo.as_path()));
    assert_eq!((code, stdout.as_str()), (0, ""), "{stderr}");
    assert!(
        stderr.contains(worktree.to_str().expect("a text path")),
        "{stderr}"
    );
    assert!(stderr.contains("branch feature"), "{stderr}");
    assert!(stderr.contains("private.ignored"), "{stderr}");
    assert!(
        stderr.contains("does not hold with the same bytes"),
        "{stderr}"
    );
    assert!(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_notice_directory(common.as_path()).is_dir(),
        "the doctor leaves the notice directory in place"
    );
    remove(root.as_path());
}
