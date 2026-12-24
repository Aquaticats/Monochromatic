//! What:
//!  Controls for the check and Clippy actions in a rented container.
//! Why:
//!  A stand-in answers for `mvm`,
//!  so nothing is rented and the exact command is read back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runner.calls).toEqual([['mvm', '--backend', 'local-beam-gcloud', 'run', ...]]);
//! ```

/// The route under test.
use super::{
    CONTAINER_IMAGE,
    CONTAINER_MEMORY_GIB,
    CONTAINER_VCPUS,
    container_line_of,
    run_the_action_in_a_container,
    runs_in_a_container,
};
/// The backend each case resolves.
use crate::guest_options_backend::GuestBackend;
/// Resolves a backend word as a call does.
use crate::guest_options_backend_resolution::resolve_guest_backend;
/// What the stand-in answers.
use crate::release_smoke_running_a_command::CommandOutcome;
/// The actions a call can name.
use crate::remote_machine_action_words::RentedAction;
/// The failure a call without an answer ends with.
use crate::remote_machine_error::RemoteMachineFailure;
/// A whole call,
/// with the preparation of a virtual machine left unbound because no case here may reach it.
use crate::remote_machine_main::{
    UnboundPreparationHooks,
    main as run_call,
};
/// The Rust release this checkout pins,
/// read as the route reads it.
use crate::remote_machine_pins::{
    rented_machine_pins,
    toolchain_lock_path,
};
/// The interface the stand-in fills.
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
/// The commit each case fetches,
/// and where a call says it comes from.
use crate::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};

/// What:
///  A stand-in that records each command and answers one outcome.
/// Why:
///  The case reads the exact words back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordingRunner = { calls: string[][]; outcome: CommandOutcome };
/// ```
struct RecordingRunner {
    /// Each command,
    /// its program first.
    calls: Vec<Vec<String>>,
    /// The exit status it answers.
    status: i32,
    /// Whether it answers that the time ran out.
    timed_out: bool,
}

/// Answers every command with the case's own outcome.
impl RemoteMachineProgramRunner for RecordingRunner {
    /// Records the words and starts nothing.
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        let mut words: Vec<String> = vec![String::from(program)];
        words.extend(args.iter().cloned());
        self.calls.push(words);
        return CommandOutcome {
            status: self.status,
            stdout: String::from("printed by the action\n"),
            stderr: String::from("a warning\n"),
            timed_out: self.timed_out,
            problem: None,
        };
    }
}

/// The backend one word names.
fn backend(word: &str) -> GuestBackend {
    return resolve_guest_backend(Some(word), None).expect("a backend this package knows");
}

/// A pushed commit at an address with a character the shell would act on.
fn fetched() -> RentedFetchedCommit {
    return RentedFetchedCommit {
        commit: String::from("0123456789012345678901234567890123456789"),
        remote_url: String::from("https://example.invalid/a repository; false.git"),
    };
}

/// The checkout this crate is built in,
/// whose lock names the Rust release.
fn root() -> String {
    let lock: String = toolchain_lock_path();
    return String::from(
        lock.strip_suffix("/chromapm.lock.json")
            .expect("the lock stands at the root"),
    );
}

/// Only the two compiling actions on the backend that offers containers rent one.
#[test]
fn only_a_compiling_action_on_the_combined_backend_rents_a_container() {
    let combined: GuestBackend = backend("local-beam-gcloud");
    assert!(runs_in_a_container(RentedAction::Check, &combined));
    assert!(runs_in_a_container(RentedAction::Clippy, &combined));
    assert!(!runs_in_a_container(RentedAction::Test, &combined));
    assert!(!runs_in_a_container(RentedAction::TestBinary, &combined));
    for word in ["beam", "gcloud", "libvirt", "ovh"] {
        assert!(
            !runs_in_a_container(RentedAction::Check, &backend(word)),
            "{word}"
        );
    }
}

/// The check compiles the fuzz package too,
/// Clippy does not,
/// and neither line holds a comma,
/// which a Cloud Run job cannot be handed.
#[test]
fn the_line_fetches_the_commit_and_runs_the_action_with_the_pinned_rust() {
    let check: String =
        container_line_of(RentedAction::Check, &fetched(), "nightly-2000-01-01", &[]);
    let clippy: String =
        container_line_of(RentedAction::Clippy, &fetched(), "nightly-2000-01-01", &[]);
    for line in [&check, &clippy] {
        assert!(
            line.starts_with("set -eu; mkdir /work; cd /work; "),
            "{line}"
        );
        assert!(
            line.contains("'https://example.invalid/a repository; false.git'"),
            "{line}"
        );
        assert!(
            line.contains("export RUSTUP_TOOLCHAIN='nightly-2000-01-01'"),
            "{line}"
        );
        assert!(!line.contains(','), "{line}");
    }
    assert!(check.contains("'cargo' 'check'"), "{check}");
    assert!(check.contains("cd ../cli.fuzz"), "{check}");
    assert!(clippy.contains("'cargo' 'clippy'"), "{clippy}");
    assert!(!clippy.contains("cli.fuzz"), "{clippy}");
}

/// One call to `mvm` does everything,
/// and its exit status is the action's.
#[test]
fn one_mvm_run_answers_the_actions_own_status_and_output() {
    let mut runner: RecordingRunner = RecordingRunner {
        calls: Vec::new(),
        status: 101,
        timed_out: false,
    };
    let mut reported: Vec<String> = Vec::new();
    let mut written: String = String::new();
    let status: i32 = run_the_action_in_a_container(
        &mut runner,
        RentedAction::Clippy,
        &backend("local-beam-gcloud"),
        &fetched(),
        root().as_str(),
        &[],
        &mut |line: &str| reported.push(String::from(line)),
        &mut |text: &str| written.push_str(text),
    )
    .expect("the container answered");
    let pinned: String = rented_machine_pins(None)
        .expect("this checkout's pins")
        .rust;
    assert_eq!(status, 101);
    assert_eq!(
        runner.calls,
        [vec![
            String::from("mvm"),
            String::from("--backend"),
            String::from("local-beam-gcloud"),
            String::from("run"),
            String::from("--image"),
            String::from(CONTAINER_IMAGE),
            String::from("--vcpus"),
            String::from(CONTAINER_VCPUS),
            String::from("--memory"),
            String::from(CONTAINER_MEMORY_GIB),
            container_line_of(RentedAction::Clippy, &fetched(), pinned.as_str(), &[]),
        ]]
    );
    assert_eq!(written, "printed by the action\n");
    assert!(
        reported.iter().any(|line| return line == "a warning"),
        "{reported:?}"
    );
}

/// A call without an answer is no pass,
/// and says how to look for what it left.
#[test]
fn a_call_that_never_ended_is_refused_and_names_the_listing() {
    let mut runner: RecordingRunner = RecordingRunner {
        calls: Vec::new(),
        status: -1,
        timed_out: true,
    };
    let refused: Result<i32, RemoteMachineFailure> = run_the_action_in_a_container(
        &mut runner,
        RentedAction::Check,
        &backend("local-beam-gcloud"),
        &fetched(),
        root().as_str(),
        &[],
        &mut |_line: &str| {},
        &mut |_text: &str| {},
    );
    let failure: RemoteMachineFailure = refused.expect_err("no answer is a refusal");
    assert!(
        failure
            .message()
            .contains("mvm --backend local-beam-gcloud list"),
        "{}",
        failure.message()
    );
}

/// What:
///  One whole Clippy call on the combined backend,
///  with a pushed commit.
/// Why:
///  The route is chosen inside the call,
///  so the cases that follow read what the call itself starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeCall(name: string): { answer: number | Error; calls: string[][] }
/// ```
fn whole_call(name: &str) -> (Result<i32, RemoteMachineFailure>, Vec<Vec<String>>) {
    // The test program itself stands in the build directory, which is where this package's tests may write.
    let program: std::path::PathBuf = std::env::current_exe().expect("the running test program");
    let build_directory: &std::path::Path = program.parent().expect("the program's folder");
    let logs: tempfile::TempDir =
        tempfile::tempdir_in(build_directory).expect("a disposable log folder");
    let mut runner: RecordingRunner = RecordingRunner {
        calls: Vec::new(),
        status: 0,
        timed_out: false,
    };
    let argv: Vec<String> = ["clippy", name, "--backend", "local-beam-gcloud"]
        .iter()
        .map(|word| return String::from(*word))
        .collect();
    let answer: Result<i32, RemoteMachineFailure> = run_call(
        &mut runner,
        &mut UnboundPreparationHooks,
        argv.as_slice(),
        root().as_str(),
        Some(logs.path().to_string_lossy().as_ref()),
        Some("one-call"),
        Some(RentedCommitSource::Fetch {
            fetched: fetched(),
        }),
        &mut |_line: &str| {},
        &mut |_text: &str| {},
    );
    return (answer, runner.calls);
}

/// A whole call rents the container and nothing else:
/// no machine is listed,
/// made or prepared.
#[test]
fn a_whole_clippy_call_starts_one_container_and_no_machine() {
    let (answer, calls) = whole_call("zz-r1");
    assert_eq!(answer.expect("the container answered"), 0);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0][3], "run", "{calls:?}");
}

/// The documentation's sample name reaches no provider.
#[test]
fn the_sample_name_rents_nothing() {
    let (answer, calls) = whole_call("sample-r1");
    let failure: RemoteMachineFailure = answer.expect_err("the sample name is refused");
    assert!(
        failure.message().contains("reached no provider"),
        "{}",
        failure.message()
    );
    assert!(calls.is_empty(), "{calls:?}");
}
