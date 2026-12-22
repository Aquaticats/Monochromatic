//! Commit fetch and archive fallback lifecycle tests of the gate call.

use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::remote_verdict_gate::remote_gate_main;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};

use crate::remote_verdict_gate_fixtures::{
    call_of,
    checks_log_of,
    gate_log_of,
    machine_with_files,
};
use crate::remote_verdict_support::{
    RecordingConsole,
    scratch_dir,
};

#[test]
fn fetch_success_checks_out_the_commit_and_skips_archive_push() {
    let scratch = scratch_dir("fetch-ok");
    let log_dir: PathBuf = scratch.path().join("logs");
    let fetched = RentedFetchedCommit {
        commit: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        remote_url: String::from("https://example.invalid/repo.git"),
    };
    let source = RentedCommitSource::Fetch {
        fetched: fetched.clone(),
    };
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0, 0]).as_str());
    machine.fetch_ok = true;
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        Some(source),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("call returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.fetches.len(), 1);
    assert_eq!(calls.fetches[0].chosen.name, "zb-r1");
    assert_eq!(calls.fetches[0].backend.kind, GuestBackendKind::Libvirt);
    assert_eq!(calls.fetches[0].fetched, fetched);
    assert_eq!(calls.fetches[0].call_token, machine.call_token);
    assert!(calls.pushes.is_empty());
    assert_eq!(calls.scripts.len(), 1);
    assert_eq!(calls.scripts[0].fetched_commit, Some(fetched.clone()));
    assert!(console.stderr.iter().any(|line| {
        return line.contains(&format!("checking out commit {}", fetched.commit));
    }));
}

#[test]
fn failed_fetch_falls_back_to_archive_push_with_one_reason_line() {
    let scratch = scratch_dir("fetch-fail");
    let log_dir: PathBuf = scratch.path().join("logs");
    let fetched = RentedFetchedCommit {
        commit: String::from("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        remote_url: String::from("https://example.invalid/repo.git"),
    };
    let source = RentedCommitSource::Fetch {
        fetched: fetched.clone(),
    };
    let mut machine = machine_with_files(gate_log_of(0).as_str(), checks_log_of([0, 0, 0]).as_str());
    machine.fetch_ok = false;
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        log_dir,
        Some(source),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("call returns");
    assert_eq!(status, 0);
    let calls = machine.calls.borrow();
    assert_eq!(calls.fetches.len(), 1);
    assert_eq!(calls.pushes.len(), 1);
    assert_eq!(calls.scripts.len(), 1);
    assert!(calls.scripts[0].fetched_commit.is_none());
    assert!(console.stderr.iter().any(|line| {
        return line.contains("could not fetch commit")
            && line.contains("pushes the worktree snapshot as before");
    }));
}
