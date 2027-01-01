//! Controls for the ending a commit has when the service made it and held it behind a reference lock,
//! and only the answer was lost:
//! the command ends with success,
//! no branch names the commit,
//! and no push of it is released.

use super::the_held_ending;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    write,
};

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::PathBuf;

/// The file the held commit changes.
const EDITED: &str = "edited.txt";

/// The subject of the held commit.
const SUBJECT: &str = "the held edit";

/// The lock the commit waited behind.
const LOCK: &str = "refs/heads/main.lock";

/// A repository with the branch at its base and the commit the branch does not name,
/// a journal,
/// and the record of the hold,
/// which is the durable state the service leaves before it answers.
fn held_state(label: &str) -> (PathBuf, PathBuf, PathBuf, Held) {
    let root: PathBuf = fixture(label);
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit");
    git(repo.as_path(), &["add", "--", EDITED]);
    git(repo.as_path(), &["commit", "--quiet", "--message", SUBJECT]);
    let held_commit: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    // The branch has not moved: the reference lock refused its write.
    git(
        repo.as_path(),
        &["update-ref", "--no-deref", "refs/heads/main", base.as_str()],
    );
    let git_dir: PathBuf = repo.join(".git");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let held: Held = Held {
        seq: 1,
        journal: journal.clone(),
        repository: repo.clone(),
        common_dir: git_dir.clone(),
        git_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base,
        new: held_commit.clone(),
        commits: vec![held_commit],
        index: git_dir.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![git_dir.join(LOCK)],
        behind: Vec::new(),
        behind_seqs: Vec::new(),
        behind_captures: Vec::new(),
        captures: Vec::new(),
        created: String::from("2026-01-01T00:00:00+00:00"),
        named_paths: Vec::new(),
    };
    write(git_dir.as_path(), &held).expect("the record of the hold");
    return (root, repo, journal, held);
}

/// What:
///  A commit the service held behind a reference lock ends the command with exit `0`,
///  names no landed commit,
///  and releases no push.
/// Why:
///  A received `held` answer ends exactly this way,
///  and the rule is that commits never fail,
///  so a command that learned the same thing from the record of the hold ends the same way.
#[test]
fn a_held_commit_ends_the_command_with_success_and_no_landed_commit() {
    let (root, repo, _journal, held) = held_state("landed-aftermath-held");
    let context: GitContext = GitContext {
        real_git: PathBuf::from("/usr/bin/git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: Some(held.common_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    let before: String = git_text(repo.as_path(), &["status", "--porcelain=v1"]);
    let ending: crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_landed_aftermath::ServiceCommit =
        the_held_ending(&context, repo.as_path(), &held);
    assert_eq!(
        ending.result.exit_code, 0,
        "the commit is made and held, so the command succeeds"
    );
    assert_eq!(
        ending.result.landed_oid, None,
        "no branch names the commit yet"
    );
    assert_eq!(
        ending.result.events,
        Vec::new(),
        "the commit ran no policy on this command"
    );
    assert!(
        ending.handoff.is_none(),
        "no push is released for a commit no branch names"
    );
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        before,
        "the ending changes nothing in the repository"
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        held.old,
        "the branch has not moved"
    );
    remove(root.as_path());
}

/// What:
///  This child's standard error becomes a pipe filled to its whole capacity,
///  with the read end kept here and read by nobody,
///  and the number of bytes the fill put in it.
/// Why:
///   The words of a held commit are written on the command's own thread unless they are handed to the
///  thread that writes standard error,
///  and a reader that stopped draining then waits in the kernel with no end:
///  this is the stream that shows which of the two happened (issue 6421).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pipeOnStandardError = () => { const [reader, writer] = pipe(); fill(writer); dup2(writer.fd, 2); return [reader, capacity] };
/// ```
#[cfg(target_os = "linux")]
fn a_full_pipe_on_standard_error() -> (std::io::PipeReader, usize) {
    use std::io::Write;
    let (reader, writer) = std::io::pipe().expect("a pipe");
    let mut filler: std::io::PipeWriter = writer.try_clone().expect("a second write end");
    // The pipe's own capacity, which is how much one fill of it holds.
    // SAFETY: `fcntl` takes a descriptor this control owns and an integer command, and writes no memory here.
    let reported: std::ffi::c_int =
        unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(&reader), libc::F_GETPIPE_SZ) };
    assert!(
        reported > 0,
        "the kernel did not report what one pipe holds: {reported}"
    );
    let capacity: usize = usize::try_from(reported).expect("a positive capacity");
    filler
        .write_all(vec![b'p'; capacity].as_slice())
        .expect("the pipe fills");
    // What: This child's own standard error becomes the full pipe, with `dup2` on descriptor 2.
    // Why:  The writing code asks for this process's standard error, and nothing outside this child sees the change.
    // SAFETY: `dup2` copies one open descriptor of this process onto another number it names; both are this child's own.
    let copied: std::ffi::c_int = unsafe {
        libc::dup2(
            std::os::fd::AsRawFd::as_raw_fd(&writer),
            libc::STDERR_FILENO,
        )
    };
    assert_eq!(
        copied,
        libc::STDERR_FILENO,
        "this child's standard error is the pipe of this control"
    );
    return (reader, capacity);
}

/// What:
///  A commit the service made and held behind a reference lock ends the command with success
///  while nobody drains its standard error.
/// Why:
///   The words of the hold are the commit's own last note,
///  and a reader that stopped draining held them for ever when they were written on the commit's own thread
///  (issue 6421).
///  The record of the hold is the whole input of that ending,
///  so this control needs no service and no command,
///  and its own standard error is a pipe it fills first.
///  A child of two runs the body,
///  because the pipe is this process's standard error and the queue
///  that writes it belongs to the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// inChild(() => { const [, capacity] = fullPipeOnStandardError(); const held = heldState(); const began = now(); expect(theHeldEnding(held).exitCode).toBe(0); expect(now() - began).toBeLessThan(5s) })
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_held_commit_s_answer_returns_while_nobody_drains_its_standard_error() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_held_commit_s_answer_returns_while_nobody_drains_its_standard_error",
        || {
            let (root, repo, _journal, held) = held_state("landed-aftermath-held-stalled");
            let (pipe, capacity): (std::io::PipeReader, usize) = a_full_pipe_on_standard_error();
            let context: GitContext = GitContext {
                real_git: PathBuf::from("/usr/bin/git"),
                overlay: Vec::new(),
                global_prefix: Vec::new(),
                common_dir: Some(held.common_dir.clone()),
                step_record: CurrentStepRecord::nothing(),
            };
            let began: std::time::Instant = std::time::Instant::now();
            let ending: crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_landed_aftermath::ServiceCommit =
                the_held_ending(&context, repo.as_path(), &held);
            let took: std::time::Duration = began.elapsed();
            assert_eq!(
                ending.result.exit_code, 0,
                "the commit is made and held, so the command succeeds"
            );
            assert_eq!(
                ending.result.landed_oid, None,
                "no branch names the commit yet"
            );
            assert!(
                took < std::time::Duration::from_secs(5),
                "the words of a held commit were said in {took:?}, so the command waited for a reader"
            );
            // What: How many bytes the pipe still holds, read without taking any.
            // Why:  The fill is the proof that nobody read the pipe, so a note that reached it cannot have.
            let mut waiting: libc::c_int = 0;
            // SAFETY: `FIONREAD` writes one integer into the buffer it is given, and the descriptor is open.
            assert_eq!(
                unsafe {
                    libc::ioctl(
                        std::os::fd::AsRawFd::as_raw_fd(&pipe),
                        libc::FIONREAD,
                        &mut waiting,
                    )
                },
                0,
                "how many bytes the pipe holds"
            );
            assert_eq!(
                usize::try_from(waiting).unwrap_or_default(),
                capacity,
                "the pipe was read by nobody, so every byte this control put in it is still there"
            );
            drop(pipe);
            remove(root.as_path());
        },
    );
}
