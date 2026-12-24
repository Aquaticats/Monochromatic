//! What:
//!  The built program run as the commit service of a worktree sweeps the repository's whole folder of
//!  lock-holder records.
//! Why:
//!  The sweep's own controls call it directly;
//!  this one shows that a serving service starts it,
//!  for the repository of the worktree it serves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plantFinishedRecords(repo); startService(repo, { lookMillis: 50 }); await until(() => planted.every(gone));
//! ```

use super::commit::{
    remove_settled,
    run_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::FixtureService;
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    folder_of,
    identity_of_process,
    record_text,
};
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{
    Child,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The switch that shortens the service's wait before it looks whether a sweep is due.
const LOOK_MILLIS_VARIABLE: &str = "CLI_GIT_TEST_ONLY_HOLDER_SWEEP_LOOK_MILLIS";

/// The wait the control's service uses.
const LOOK_MILLIS: &str = "50";

/// How long the control waits for the service's sweep.
const CEILING: Duration = Duration::from_secs(60);

/// What a record calls the line about the process that wrote it,
/// as `lock_holder_records.rs` spells it.
const SELF_KIND: &str = "self";

/// A process number above the kernel's largest,
/// so no process has it.
const UNGIVEN_PID: i64 = 99_000_000;

/// A serving service removes a finished record from the folder of the worktree's repository.
#[test]
fn a_serving_service_sweeps_the_lock_holder_records_of_its_repository() {
    let fixture = fixture("service-sweeps-holder-records");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    // A wrapped commit leaves the note that names the worktree of this instance.
    std::fs::write(repo.join("a.txt"), "first\n").expect("a file to commit");
    git(&fixture, &repo, &["add", "--", "a.txt"]);
    let observed = run_commit(
        &fixture,
        &repo,
        &["commit", "--quiet", "--message=first", "a.txt"],
    );
    assert_eq!(observed.code, Some(0), "the wrapped commit landed");
    service.stop_all();
    let own: String = identity_of_process(i64::from(std::process::id())).expect("own identity");
    let folder: PathBuf = folder_of(repo.join(".git").as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    let planted: PathBuf = folder.join("planted");
    std::fs::write(
        planted.as_path(),
        record_text(&[(SELF_KIND, UNGIVEN_PID, own)]),
    )
    .expect("a planted record");
    // A sweep of the earlier service would have left its note; this control asks about the next one.
    let _no_note: std::io::Result<()> =
        std::fs::remove_file(repo.join(".git").join("cli-git-lock-holders-sweep"));
    let journal: PathBuf = fixture.root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal's folder");
    let child: Child = spawn_owned(
        crate::support_fixture_service_start::service_command()
            .env("XDG_RUNTIME_DIR", service.runtime.as_path())
            .env(LOOK_MILLIS_VARIABLE, LOOK_MILLIS)
            .args(["--journal"])
            .arg(journal.as_path())
            .arg("--path")
            .arg(service.runtime.join("sweeping-service.sock"))
            .args([
                "--instance",
                instance_of(repo.join(".git").as_path()).as_str(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(crate::support_fixture_service_start::the_stream_a_fixture_service_writes_to()),
    )
    .expect("a service starts");
    let began: Instant = Instant::now();
    while planted.exists() && began.elapsed() < CEILING {
        std::thread::sleep(Duration::from_millis(20));
    }
    let gone: bool = !planted.exists();
    let mut child: Child = child;
    let _killed = child.kill();
    let _waited = wait_within(child, CEILING);
    assert!(gone, "the serving service never swept the planted record");
    remove_settled(&fixture);
}
