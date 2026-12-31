//! Controls for destroy with a name and with --all over the package's native stand-in mvm.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_create::make_the_machine_when_none_is_listed;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

struct StandInFixture {
    root: tempfile::TempDir,
    bin: PathBuf,
    home: PathBuf,
    runtime: PathBuf,
}

impl StandInFixture {
    fn new(
        prefix: &str,
        mvm_answers: Value,
        node_answers: Value,
    ) -> Self {
        let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("rented-destroy-tests");
        fs::create_dir_all(base.as_path()).expect("fixture base");
        let root: tempfile::TempDir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(base.as_path())
            .expect("fixture folder");
        let bin: PathBuf = root.path().join("bin");
        let logs: PathBuf = root.path().join("logs");
        let home: PathBuf = root.path().join("home");
        let runtime: PathBuf = root.path().join("runtime");
        let standins: PathBuf = root.path().join("standins");
        for directory in [&bin, &logs, &home, &runtime, &standins] {
            fs::create_dir_all(directory.as_path()).expect("fixture folder is made");
        }
        let stand_in: &str = env!("CARGO_BIN_EXE_guest_execution_stand_in_program");
        for program in ["mvm", "node"] {
            symlink(stand_in, bin.join(program)).expect("stand-in link");
        }
        fs::write(standins.join("mvm.json"), format!("{mvm_answers}\n")).expect("mvm answers");
        fs::write(standins.join("node.json"), format!("{node_answers}\n")).expect("node answers");
        return Self {
            root,
            bin,
            home,
            runtime,
        };
    }

    fn command(
        &self,
        binary: &str,
        arguments: &[&str],
    ) -> Output {
        let temporary: PathBuf = self.root.path().join("tmp");
        fs::create_dir_all(temporary.as_path()).expect("fixture tmp folder");
        let path_text: String = format!("{}:/usr/bin:/bin", self.bin.to_string_lossy());
        let mut command = Command::new(binary);
        command
            .args(arguments)
            .current_dir(self.root.path())
            .env("PATH", path_text)
            .env(
                "GUEST_EXECUTION_STANDIN_DIR",
                self.root.path().to_string_lossy().as_ref(),
            )
            .env("HOME", self.home.as_path())
            .env("XDG_RUNTIME_DIR", self.runtime.as_path())
            .env("TMPDIR", temporary.as_path())
            .env_remove("MVM_BACKEND")
            .env_remove("MVM_OVH_FLAVOR")
            .env_remove("DBUS_SESSION_BUS_ADDRESS");
        return output_of_within_bound(&mut command, Duration::from_secs(30))
            .expect("command ends within its bound");
    }

    fn calls(&self) -> Vec<Value> {
        let path: PathBuf = self.root.path().join("standin-calls.jsonl");
        let text: String = fs::read_to_string(path.as_path()).unwrap_or_default();
        return text
            .split('\n')
            .filter(|line| return !line.is_empty())
            .map(|line| return serde_json::from_str(line).expect("call record"))
            .collect();
    }
}

fn answer(
    status: i64,
    stdout: Option<&str>,
) -> Value {
    let mut fields = serde_json::Map::new();
    fields.insert(String::from("status"), Value::from(status));
    if let Some(text) = stdout {
        fields.insert(String::from("stdout"), Value::String(text.to_owned()));
    }
    return Value::Object(fields);
}

fn answers_of(entries: Vec<Value>) -> Value {
    return Value::Array(entries);
}

fn listing_answer(text: &str) -> Value {
    return answer(0, Some(text));
}

fn listed_then_empty(listed: &str) -> Value {
    return answers_of(vec![listing_answer(listed), answer(0, Some(""))]);
}

fn zero_answers() -> Value {
    return answers_of(vec![answer(0, None)]);
}

fn destroyed_names(calls: &[Value]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for call in calls {
        if call["program"].as_str() != Some("node") {
            continue;
        }
        let arguments: &Vec<Value> = call["args"].as_array().expect("node args");
        let at: Option<usize> = arguments
            .iter()
            .position(|word| return word.as_str() == Some("--name"));
        if let Some(index) = at
            && let Some(name) = arguments
                .get(index.saturating_add(1))
                .and_then(Value::as_str)
        {
            names.push(name.to_owned());
        }
    }
    return names;
}

fn stderr_of(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
}

fn gate_binary() -> &'static str {
    return env!("CARGO_BIN_EXE_run_remote_gate");
}

fn machine_binary() -> &'static str {
    return env!("CARGO_BIN_EXE_manage_remote_machine");
}

#[test]
fn a_running_round_survives_the_destroy_of_another_name_of_its_prefix() {
    let running: &str = "rb-a                    active\nrb-a-checks             active\n";
    let fixture: StandInFixture = StandInFixture::new(
        "survives-another-name",
        listing_answer(running),
        zero_answers(),
    );
    let output: Output = fixture.command(
        gate_binary(),
        &["--prefix", "rb-", "--backend", "libvirt", "destroy", "rb-b"],
    );
    let stderr: String = stderr_of(&output);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(
        destroyed_names(fixture.calls().as_slice()).is_empty(),
        "{stderr}"
    );
    assert!(
        stderr.contains("'rb-b' of the round 'rb-b' is not on the listing"),
        "{stderr}"
    );
    assert!(
        stderr.contains("'rb-b-checks' of the round 'rb-b' is not on the listing"),
        "{stderr}"
    );
    assert!(stderr.contains("nothing of the round 'rb-b'"), "{stderr}");
    assert!(!stderr.contains("ending 'rb-a'"), "{stderr}");
    assert!(!stderr.contains("ending 'rb-a-checks'"), "{stderr}");
}

#[test]
fn a_named_destroy_ends_only_the_named_gate_machine_and_its_checks_machine() {
    let listed: &str = "rb-a                    active\nrb-a-checks             active\nrb-b                    active\nrb-b-checks             active\n";
    let fixture: StandInFixture = StandInFixture::new(
        "named-form",
        listed_then_empty(listed),
        answers_of(vec![answer(0, None), answer(0, None)]),
    );
    let output: Output = fixture.command(
        gate_binary(),
        &["--prefix", "rb-", "--backend", "libvirt", "destroy", "rb-b"],
    );
    let stderr: String = stderr_of(&output);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        destroyed_names(fixture.calls().as_slice()),
        vec![String::from("rb-b"), String::from("rb-b-checks")]
    );
    assert!(stderr.contains("nothing of the round 'rb-b'"), "{stderr}");
    assert!(!stderr.contains("nothing of the prefix 'rb-'"), "{stderr}");
}

#[test]
fn a_destroy_all_ends_every_machine_of_the_prefix_after_saying_whose_round_answers() {
    let listed: &str = "rb-a                    active\nrb-a-checks             active\nrb-b                    active\nrb-b-checks             active\n";
    let fixture: StandInFixture =
        StandInFixture::new("all-form", listed_then_empty(listed), zero_answers());
    let output: Output = fixture.command(
        gate_binary(),
        &[
            "--prefix",
            "rb-",
            "--backend",
            "libvirt",
            "destroy",
            "--all",
        ],
    );
    let stderr: String = stderr_of(&output);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let first_line: &str = stderr.lines().next().unwrap_or_default();
    assert_eq!(
        first_line,
        "git-policy rented machine: --all ends every machine of the prefix 'rb-' on the libvirt backend whose round still answers: 'rb-a', 'rb-a-checks', 'rb-b', 'rb-b-checks'"
    );
    assert_eq!(
        destroyed_names(fixture.calls().as_slice()),
        vec![
            String::from("rb-a"),
            String::from("rb-a-checks"),
            String::from("rb-b"),
            String::from("rb-b-checks"),
        ]
    );
    assert!(
        stderr.contains(
            "nothing of the prefix 'rb-' is left standing on the libvirt backend: 4 ended"
        ),
        "{stderr}"
    );
}

#[test]
fn a_name_that_never_was_counts_as_done_and_ends_nothing() {
    let listed: &str = "rb-a                    active\nrb-a-checks             active\n";
    let fixture: StandInFixture =
        StandInFixture::new("never-was", listing_answer(listed), zero_answers());
    let output: Output = fixture.command(
        gate_binary(),
        &["--prefix", "rb-", "--backend", "libvirt", "destroy", "rb-z"],
    );
    let stderr: String = stderr_of(&output);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(
        destroyed_names(fixture.calls().as_slice()).is_empty(),
        "{stderr}"
    );
    assert!(
        stderr.contains("'rb-z' of the round 'rb-z' is not on the listing"),
        "{stderr}"
    );
    assert!(
        stderr.contains("'rb-z-checks' of the round 'rb-z' is not on the listing"),
        "{stderr}"
    );
    assert!(stderr.contains("0 ended"), "{stderr}");
}

#[test]
fn the_everyday_destroy_task_takes_the_same_two_forms() {
    let listed: &str = "rb-a                    active\nrb-b                    active\nrb-b-checks             active\n";
    let named_fixture: StandInFixture =
        StandInFixture::new("manage-named", listed_then_empty(listed), zero_answers());
    let named: Output = named_fixture.command(
        machine_binary(),
        &["destroy", "--backend", "libvirt", "rb-b"],
    );
    let named_stderr: String = stderr_of(&named);
    assert_eq!(named.status.code(), Some(0), "{named_stderr}");
    assert_eq!(
        destroyed_names(named_fixture.calls().as_slice()),
        vec![String::from("rb-b"), String::from("rb-b-checks")]
    );
    let all_fixture: StandInFixture =
        StandInFixture::new("manage-all", listed_then_empty(listed), zero_answers());
    let all: Output = all_fixture.command(
        machine_binary(),
        &["destroy", "--all", "--prefix", "rb", "--backend", "libvirt"],
    );
    let all_stderr: String = stderr_of(&all);
    assert_eq!(all.status.code(), Some(0), "{all_stderr}");
    assert!(all_stderr.contains(
        "--all ends every machine of the prefix 'rb-' on the libvirt backend whose round still answers: 'rb-a', 'rb-b', 'rb-b-checks'"
    ), "{all_stderr}");
    assert_eq!(
        destroyed_names(all_fixture.calls().as_slice()),
        vec![
            String::from("rb-a"),
            String::from("rb-b"),
            String::from("rb-b-checks"),
        ]
    );
}

struct StandingRoundRunner {
    recipe_calls: usize,
}

impl RemoteMachineProgramRunner for StandingRoundRunner {
    fn run_command(
        &mut self,
        program: &str,
        _args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        if program == "node" {
            self.recipe_calls += 1;
            return CommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        return CommandOutcome {
            status: 0,
            stdout: String::from("rb-a                    active\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

#[test]
fn a_refused_round_names_the_running_round_and_offers_a_prefix_then_waiting() {
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("rented-destroy-tests");
    fs::create_dir_all(base.as_path()).expect("fixture base");
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix("standing-round")
        .tempdir_in(base.as_path())
        .expect("scratch");
    let mut runner = StandingRoundRunner {
        recipe_calls: 0,
    };
    let chosen: GuestFacts = GuestFacts {
        name: String::from("rb-b"),
        log_dir: scratch.path().to_string_lossy().into_owned(),
    };
    let backend = guest_backend_of(kind_of("libvirt").expect("libvirt backend"));
    let result = make_the_machine_when_none_is_listed(
        &mut runner,
        &chosen,
        &backend,
        None,
        &mut |_line: &str| {},
    );
    let error = result.expect_err("another round standing refuses the create");
    let message: String = String::from(error.message());
    assert!(message.contains("'rb-a'"), "{message}");
    assert!(message.contains("prefix of its own"), "{message}");
    assert!(message.contains("wait for that round to end"), "{message}");
    assert!(!message.contains("destroy"), "{message}");
    assert_eq!(runner.recipe_calls, 0, "{message}");
}

#[test]
fn a_machine_name_is_still_required_without_the_all_word() {
    let fixture: StandInFixture =
        StandInFixture::new("parser-refusals", answers_of(Vec::new()), zero_answers());
    let output: Output = fixture.command(
        gate_binary(),
        &["--prefix", "rb-", "--backend", "libvirt", "destroy"],
    );
    let stderr: String = stderr_of(&output);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("no machine named"), "{stderr}");
    assert!(stderr.contains("--all"), "{stderr}");
}
