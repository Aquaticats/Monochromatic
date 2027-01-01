//! What:
//!  The facts one record of a removed worktree carries,
//!  against real Git:
//!  the `HEAD` the worktree was on,
//!  the number of tracked paths that differed,
//!  and the sentence that says what was not counted.
//! Why:
//!  The owner asked for one line naming the worktree,
//!  whether `--force` was given,
//!  and what the removal took,
//!  and the line must never claim the worktree was clean when a removal takes more than it counted.

use super::{
    CHANGED_PATHS_CEILING,
    changed_paths,
    removal_facts,
    removal_target,
    worktree_head,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::git_status;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_facts::AuditFact;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a `mkfifo` that never answers fails this control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of;
/// The ceiling one child of a test is given,
/// which is the crate's own bound for the `mkfifo` this file starts.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    slot_of,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    read_binding_reading,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// A context that reads a repository through `-C`.
fn context(repo: &std::path::Path) -> GitContext {
    return GitContext {
        real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        overlay: isolated_overlay(),
        global_prefix: vec![OsString::from("-C"), repo.as_os_str().to_os_string()],
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// The value of one named fact,
/// or empty text when the record carries none.
fn value(
    facts: &[AuditFact],
    name: &'static str,
) -> String {
    for fact in facts {
        if fact.name() != name {
            continue;
        }
        return match fact {
            AuditFact::Text(_, text) => text.clone(),
            AuditFact::Flag(_, flag) => String::from(if *flag { "true" } else { "false" }),
            AuditFact::NestedRepositories(_) => String::new(),
        };
    }
    return String::new();
}

/// Real Git:
///  a linked worktree on a branch with one tracked edit answers all four facts.
#[test]
fn the_head_is_not_claimed_where_the_configuration_moves_the_ref_store() {
    let root: PathBuf = fixture("worktree-audit-moved-ref-store");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../linked"],
    );
    let linked: PathBuf = root.join("linked");
    assert_eq!(
        worktree_head(linked.as_path()).as_deref(),
        Some("refs/heads/topic")
    );
    let moved: String = format!("files://{}", repo.join(".git").display());
    git(
        repo.as_path(),
        &["config", "core.repositoryformatversion", "1"],
    );
    git(
        repo.as_path(),
        &["config", "extensions.refStorage", moved.as_str()],
    );
    assert_eq!(worktree_head(linked.as_path()), None);
}

#[test]
fn real_git_answers_the_head_and_the_tracked_changes() {
    let root: PathBuf = fixture("worktree-audit");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../linked"],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    std::fs::write(linked.join("untracked.txt"), b"not counted\n").expect("untracked file");

    // The target is read before anything removes it.
    assert_eq!(
        worktree_head(linked.as_path()).as_deref(),
        Some("refs/heads/topic")
    );
    let reading: GitContext = context(repo.as_path());
    assert_eq!(changed_paths(&reading, linked.as_path()), Some(1));
    let facts: Vec<AuditFact> =
        removal_facts(&reading, linked.as_path(), OsStr::new("../linked"), true);
    assert_eq!(value(&facts, "worktree"), "../linked");
    assert_eq!(value(&facts, "force"), "true");
    assert_eq!(value(&facts, "head"), "refs/heads/topic");
    assert_eq!(value(&facts, "changed"), "1");
    assert_eq!(value(&facts, "counted"), "tracked changes only");

    // A clean worktree says zero, and a worktree Git cannot read answers nothing.
    git(linked.as_path(), &["stash", "push", "--quiet"]);
    assert_eq!(changed_paths(&reading, linked.as_path()), Some(0));
    assert_eq!(
        changed_paths(&reading, Path::new("/nonexistent-worktree")),
        None
    );
    assert_eq!(worktree_head(Path::new("/nonexistent-worktree")), None);
    let missing: Vec<AuditFact> = removal_facts(
        &reading,
        Path::new("/nonexistent"),
        OsStr::new("/nonexistent"),
        false,
    );
    assert_eq!(value(&missing, "changed"), "");
    assert_eq!(value(&missing, "force"), "false");
    assert_eq!(value(&missing, "counted"), "tracked changes only");

    // A relative target is joined to the directory the command runs in, which is the repository here, and read there.
    let joined: PathBuf = removal_target(&reading, OsStr::new("../linked"), repo.as_path());
    assert_eq!(
        std::fs::canonicalize(joined.as_path()).expect("the joined target"),
        linked
    );
    assert_eq!(changed_paths(&reading, joined.as_path()), Some(0));
    remove(root.as_path());
}

/// A `.git` that is not a regular file is never opened:
/// a FIFO with no writer would hold the removal for ever.
#[test]
fn a_pointer_that_is_not_a_regular_file_is_never_opened() {
    let root: PathBuf = fixture("worktree-audit-fifo");
    let linked: PathBuf = root.join("linked");
    std::fs::create_dir(&linked).expect("linked directory");
    // What: `std::process::Command::new` builds the `mkfifo` call for the pointer a removal must never open.
    // Why:  the control's claim is about a `.git` that is a pipe, so one has to exist at that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('mkfifo').arg(join(linked, '.git')).stdin('ignore');
    // ```
    let mut command: std::process::Command = std::process::Command::new("mkfifo");
    command
        .arg(linked.join(".git"))
        .stdin(std::process::Stdio::null());
    // What: `output_of_within_bound` runs `mkfifo` and ends it at `CHILD_TEST_DEADLINE`.
    // Why:  `mkfifo` makes one inode and answers at once, so the ceiling only stops a hang, and a hang here would hold
    //  the control that proves the audit never opens a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(command, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let made: std::process::Output =
        output_of_within_bound(&mut command, CHILD_TEST_DEADLINE).expect("mkfifo runs");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(made.stderr.as_slice())
    );
    // The question runs on another thread, so a read that waits cannot hold this control for ever.
    let (sender, receiver) = std::sync::mpsc::channel::<Option<String>>();
    let asked: PathBuf = linked.clone();
    let _asker = std::thread::spawn(move || {
        // A receiver that is gone means the control already failed; nobody is left to tell.
        let _sent = sender.send(worktree_head(asked.as_path()));
    });
    let answer: Option<String> = match receiver.recv_timeout(std::time::Duration::from_secs(10)) {
        Ok(found) => found,
        Err(_) => panic!("the audit opened the FIFO and never returned"),
    };
    assert_eq!(answer, None);
    // A directory named `.git` is a main worktree, which a removal never names.
    std::fs::remove_file(linked.join(".git")).expect("drop the FIFO");
    std::fs::create_dir(linked.join(".git")).expect("main worktree directory");
    assert_eq!(worktree_head(linked.as_path()), None);
    remove(root.as_path());
}

/// A relative `gitdir:` pointer is resolved against the worktree it sits in,
/// not against the directory the wrapper happens to run in.
#[test]
fn a_relative_pointer_is_resolved_against_its_worktree() {
    let root: PathBuf = fixture("worktree-audit-relative");
    let linked: PathBuf = root.join("linked");
    let own: PathBuf = linked.join("own-git-dir");
    std::fs::create_dir_all(&own).expect("own Git directory");
    std::fs::write(own.join("HEAD"), b"ref: refs/heads/topic\n").expect("HEAD");
    std::fs::write(linked.join(".git"), b"gitdir: ./own-git-dir\n").expect("pointer file");
    assert_eq!(
        worktree_head(linked.as_path()),
        Some(String::from("refs/heads/topic"))
    );
    // An absolute pointer is read as it is written.
    std::fs::write(
        linked.join(".git"),
        format!("gitdir: {}\n", own.display()).as_bytes(),
    )
    .expect("pointer file");
    assert_eq!(
        worktree_head(linked.as_path()),
        Some(String::from("refs/heads/topic"))
    );
    // A pointer Git would refuse names no Git directory.
    std::fs::write(linked.join(".git"), b"not a pointer\n").expect("pointer file");
    assert_eq!(worktree_head(linked.as_path()), None);
    remove(root.as_path());
}

/// Real Git:
///  a removal names the worktree by its path or by a unique path suffix,
///  and the resolution names the same worktree Git removes in each spelling,
///  or the named path where no worktree matches.
#[test]
fn real_git_resolves_the_worktree_a_removal_names() {
    let root: PathBuf = fixture("worktree-audit-suffix");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let parent: PathBuf = root.join("worktrees");
    std::fs::create_dir(&parent).expect("worktrees directory");
    let linked: PathBuf = parent.join("topic");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            "../worktrees/topic",
        ],
    );
    let reading: GitContext = context(repo.as_path());
    // The exact path, in both spellings Git accepts for it.
    let name: &OsStr = linked.file_name().expect("a name");
    assert_eq!(removal_target(&reading, name, repo.as_path()), linked);
    assert_eq!(
        removal_target(&reading, OsStr::new("../worktrees/topic"), repo.as_path()),
        linked
    );
    // A unique suffix of the registered path, where the command's own directory holds no such worktree.
    std::fs::create_dir(repo.join("topic")).expect("a directory of the same name");
    assert_eq!(
        removal_target(&reading, OsStr::new("topic"), repo.as_path()),
        linked
    );
    // A name no worktree answers is the path the command named, so the record reads that and says nothing about
    //  another directory.
    assert_eq!(
        removal_target(&reading, OsStr::new("no-such-worktree"), repo.as_path()),
        repo.join("no-such-worktree")
    );
    // The control: Git removes that worktree under exactly the suffix this resolution names.
    let removed: std::process::Output =
        git_status(repo.as_path(), &["worktree", "remove", "--force", "topic"]);
    assert!(
        removed.status.success(),
        "{}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(!linked.exists());
    remove(root.as_path());
}

/// Real Git:
///  a worktree whose path holds a line break is listed whole,
///  so a removal by its unique suffix resolves to that worktree and not to a directory beside the command.
#[test]
fn real_git_resolves_a_worktree_whose_path_holds_a_line_break() {
    let root: PathBuf = fixture("worktree-audit-line-break");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let parent: PathBuf = root.join("worktrees");
    std::fs::create_dir(&parent).expect("worktrees directory");
    let linked: PathBuf = parent.join("line\nbreak/chapter");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "chapter",
            "../worktrees/line\nbreak/chapter",
        ],
    );
    assert!(
        linked.is_dir(),
        "the control needs a worktree whose path holds a line break"
    );
    let reading: GitContext = context(repo.as_path());
    // The listed paths keep the line break, so the suffix names this worktree.
    assert_eq!(
        removal_target(&reading, OsStr::new("chapter"), repo.as_path()),
        linked
    );
    // The control: Git removes that worktree under exactly that suffix.
    std::fs::create_dir(repo.join("chapter")).expect("a directory of the same name");
    let removed: std::process::Output = git_status(
        repo.as_path(),
        &["worktree", "remove", "--force", "chapter"],
    );
    assert!(
        removed.status.success(),
        "{}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(!linked.exists());
    remove(root.as_path());
}

/// What:
///  A Git whose `status` answers late and whose every other subcommand is real Git,
///  with a context that reads through it.
/// Why:
///   The count is a best-effort fact read before a removal,
///  and this control has to make that one read take longer than the
///       bound the wrapper gives it without making any other read slow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shim = `#!/bin/sh\nfor word in "$@"; do [ "$word" = status ] && sleep 6; done\nexec git "$@"`;
/// ```
#[cfg(unix)]
fn a_git_whose_status_is_late(
    root: &Path,
    seconds: u32,
) -> GitContext {
    let shim: PathBuf = root.join("late-status-git");
    let script: String = format!(
        "#!/bin/sh\nfor word in \"$@\"; do\n  if [ \"$word\" = status ]; then sleep {seconds}; fi\ndone\nexec {} \"$@\"\n",
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    return GitContext {
        real_git: shim,
        // The in-process readers are off, so the read this control times is the Git process the person waits on.
        overlay: isolated_overlay()
            .into_iter()
            .chain(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off())
            .collect(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// What:
///  A removal whose read of the tracked changes takes longer than the bound
///  leaves the count out and holds the removal only up to the bound,
///  while the cheap facts of the line are all still there.
/// Why:
///  A whole `git status` of the target parses its index and stats every tracked path,
///  so a disk other sessions are hammering makes it take seconds;
///  the owner asked for the line "without making the removal slow",
///  and a wait on a best-effort fact is the one thing this line must never cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = removalFacts(contextWithLateStatus, linked, '../linked', true);
/// expect(value(facts, 'changed')).toBe(''); expect(elapsed).toBeLessThan(5000);
/// ```
#[cfg(unix)]
#[test]
fn a_read_of_the_tracked_changes_past_its_bound_leaves_the_count_out() {
    let root: PathBuf = fixture("worktree-audit-bound");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../linked"],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // The positive control: the same fixture through a Git that answers at once names the one changed path.
    let prompt: GitContext = context(repo.as_path());
    assert_eq!(changed_paths(&prompt, linked.as_path()), Some(1));
    let late: GitContext = a_git_whose_status_is_late(root.as_path(), 6);
    let began: std::time::Instant = std::time::Instant::now();
    let facts: Vec<AuditFact> =
        removal_facts(&late, linked.as_path(), OsStr::new("../linked"), true);
    let took: std::time::Duration = began.elapsed();
    assert_eq!(
        value(&facts, "changed"),
        "",
        "a read the bound ended answers nothing, and the line leaves the count out"
    );
    // The bound ends the read; the late status would otherwise hold this line for its own six seconds.
    assert!(
        took < CHANGED_PATHS_CEILING + std::time::Duration::from_secs(1),
        "the removal waited {took:?} on a best-effort count"
    );
    // Everything the line can read cheaply is still recorded, so a loss stays attributable.
    assert_eq!(value(&facts, "worktree"), "../linked");
    assert_eq!(value(&facts, "force"), "true");
    assert_eq!(value(&facts, "head"), "refs/heads/topic");
    assert_eq!(value(&facts, "counted"), "tracked changes only");
    remove(root.as_path());
}

/// What:
///  A removal whose read of the tracked changes starts a program that ignores the request to end
///  leaves the count out and holds the removal only up to the bound it set,
///  while the cheap facts of the line are all still there.
/// Why:
///   The bound on this read is the whole hold the removal pays for a best-effort fact,
///  and the ending of a read already past its bound
///       gave a tree five seconds to go of its own accord before it was killed,
///  so a removal whose status was held by such a
///       program took 7.2 s on 2026-11-11 against the two seconds the bound names
///  (`~/temp/agent/kimi-reviews/worktree-remove-does-not-wait-on-a-read-only-git-round-210/review.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = removalFacts(contextWithAStubbornStatus, linked, '../linked', true);
/// expect(value(facts, 'changed')).toBe(''); expect(elapsed).toBeLessThan(CHANGED_PATHS_CEILING + 1000);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_read_whose_git_ignores_the_request_to_end_holds_the_removal_only_to_its_bound() {
    let root: PathBuf = fixture("worktree-audit-stubborn");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../linked"],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // The positive control: the same fixture through a Git that answers at once names the one changed path.
    let prompt: GitContext = context(repo.as_path());
    assert_eq!(changed_paths(&prompt, linked.as_path()), Some(1));
    let stubborn: GitContext = a_git_whose_status_ignores_the_request_to_end(root.as_path());
    let began: std::time::Instant = std::time::Instant::now();
    let facts: Vec<AuditFact> =
        removal_facts(&stubborn, linked.as_path(), OsStr::new("../linked"), true);
    let took: std::time::Duration = began.elapsed();
    assert_eq!(
        value(&facts, "changed"),
        "",
        "a read the bound ended answers nothing, and the line leaves the count out"
    );
    assert!(
        took < CHANGED_PATHS_CEILING + std::time::Duration::from_secs(1),
        "the removal waited {took:?} on a best-effort count whose bound is {CHANGED_PATHS_CEILING:?}"
    );
    assert_eq!(value(&facts, "worktree"), "../linked");
    assert_eq!(value(&facts, "force"), "true");
    assert_eq!(value(&facts, "head"), "refs/heads/topic");
    assert_eq!(value(&facts, "counted"), "tracked changes only");
    remove(root.as_path());
}

/// What:
///  A Git whose `status` hands its streams to a program that ignores the request to end,
///  and whose every other subcommand is real Git,
///  with a context that reads through it.
/// Why:
///   The count is read under a bound that is the whole hold the removal pays for it,
///  so the control of that bound has to make the ending of a read cost its grace:
///  a read that goes of its own accord cannot show one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shim = `#!/bin/sh\nfor word in "$@"; do [ "$word" = status ] && { sh -c 'trap "" TERM; exec sleep 60' & sleep 60; }; done\nexec git "$@"`;
/// ```
#[cfg(target_os = "linux")]
fn a_git_whose_status_ignores_the_request_to_end(root: &Path) -> GitContext {
    let shim: PathBuf = root.join("stubborn-status-git");
    let script: String = format!(
        "#!/bin/sh\nfor word in \"$@\"; do\n  if [ \"$word\" = status ]; then\n    sh -c 'trap \"\" TERM; exec sleep 60' &\n    sleep 60\n  fi\ndone\nexec {} \"$@\"\n",
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    return GitContext {
        real_git: shim,
        // The in-process readers are off, so the read this control times is the Git process the person waits on.
        overlay: isolated_overlay()
            .into_iter()
            .chain(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off())
            .collect(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// What:
///  A `gitdir:` pointer that names a Git directory whose own path is not UTF-8 text names that directory.
/// Why:
///   The pointer was read as UTF-8 text,
/// so such a worktree's facts were reported as unread
///  and a removal recorded nothing about what it took.
#[test]
fn a_pointer_to_a_directory_that_is_not_text_names_it() {
    if !in_a_fixture_root_taking_any_name(
        "saving_copies_of_what_a_command_would_throw_away::the_facts_one_worktree_removal_audit_line_carries::worktree_audit::tests::a_pointer_to_a_directory_that_is_not_text_names_it",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("worktree-audit-pointer-not-text");
    let linked: PathBuf = root.join("linked");
    let own: PathBuf = linked.join(OsString::from_vec(b"own\xefgit".to_vec()));
    std::fs::create_dir_all(&own).expect("own Git directory");
    std::fs::write(own.join("HEAD"), b"ref: refs/heads/topic\n").expect("HEAD");
    let mut pointer: Vec<u8> = Vec::from(b"gitdir: ".as_slice());
    pointer.extend_from_slice(path_bytes_of(own.as_path()));
    pointer.push(b'\n');
    std::fs::write(linked.join(".git"), pointer).expect("pointer file");
    assert_eq!(
        worktree_head(linked.as_path()),
        Some(String::from("refs/heads/topic"))
    );
    remove(root.as_path());
}

/// What:
///  Real Git:
///  a worktree whose administrative directory name ends in a space still names its `HEAD`.
/// Why:
///   Every ASCII whitespace byte was taken from the pointer,
///  so the space that belongs to the directory name went with the terminator,
/// no `HEAD` sat at the name left,
///  and the record of that removal said nothing about the branch the worktree was on.
#[test]
fn real_git_keeps_the_head_of_a_worktree_whose_administration_ends_in_a_space() {
    let root: PathBuf = fixture("worktree-audit-admin-space");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    // Git registers the worktree under the repository's own Git directory.
    let administration: PathBuf = repo.join(".git").join("worktrees").join("linked");
    let spaced: PathBuf = administration.with_file_name("linked ");
    std::fs::rename(administration.as_path(), spaced.as_path())
        .expect("the administrative directory is renamed");
    let mut pointer: Vec<u8> = Vec::from(b"gitdir: ".as_slice());
    pointer.extend_from_slice(path_bytes_of(spaced.as_path()));
    pointer.push(b'\n');
    std::fs::write(linked.join(".git"), pointer).expect("pointer file");
    // Real Git keeps the space and reads that worktree, so a removal meets exactly this pointer.
    let read: std::process::Output = git_status(linked.as_path(), &["symbolic-ref", "HEAD"]);
    assert!(
        read.status.success(),
        "{}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(read.stdout.as_slice()).trim_end(),
        "refs/heads/topic"
    );
    assert_eq!(
        worktree_head(linked.as_path()),
        Some(String::from("refs/heads/topic"))
    );
    remove(root.as_path());
}

/// What:
///  A worktree whose repository holds a filled binding record under its slot name is not counted by a status start.
#[test]
fn a_bound_clone_worktree_leaves_the_count_out_and_starts_no_status() {
    let root: PathBuf = fixture("worktree-audit-bound-clone");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf = root.join("topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(linked.join(".git")).expect("pointer reads");
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Filled,
            linked.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        slot_of(linked.as_path()).expect("the slot name").as_str(),
    );
    let home: PathBuf = home_folder(common.as_path());
    let record = read_binding_reading(home.as_path(), "topic");
    assert!(
        matches!(record, BindingReading::Record(_)),
        "the fixture holds a readable binding record"
    );
    let shim: PathBuf = root.join("counting-git");
    let starts: PathBuf = root.join("starts.log");
    let script: String = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec {} \"$@\"\n", starts.display(), monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    let reading: GitContext = GitContext {
        real_git: shim,
        overlay: isolated_overlay().into_iter().chain(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off()).collect(),
        global_prefix: Vec::new(),
        common_dir: Some(common.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    let facts: Vec<AuditFact> =
        removal_facts(&reading, linked.as_path(), OsStr::new("../topic"), false);
    assert_eq!(value(&facts, "changed"), "");
    assert_eq!(value(&facts, "head"), "refs/heads/topic");
    let log: String = std::fs::read_to_string(starts.as_path()).unwrap_or_default();
    assert!(
        !log.split_whitespace().any(|word| return word == "status"),
        "the audit started no status for a bound clone: {log}"
    );
    remove(root.as_path());
}
