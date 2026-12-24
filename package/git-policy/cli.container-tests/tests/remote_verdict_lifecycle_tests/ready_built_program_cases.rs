//! The gate's program built where the gate is started:
//! ready built,
//! another commit,
//! a changed tree,
//! a failed build,
//! a failed copy and a copy that does not start on the machine.

use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use git_policy_cli_container_tests::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
use git_policy_cli_container_tests::remote_prepare_gate_program_lines::gate_program_lines_of;
use git_policy_cli_container_tests::remote_ready_program_build::{
    PROGRAM_CRATE_FOLDER,
    PROGRAM_NAME,
    ReadyProgram,
    ReadyProgramInputs,
    ready_program_of,
};
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};

use crate::remote_verdict_support::{
    FakeMachine,
    RecordingConsole,
    scratch_dir,
};

/// The commit the stand-in tree is at.
const HEAD: &str = "made-up-head";

/// A Git that answers from what a test states.
struct StandInGit {
    /// What `git status --porcelain` answers,
    /// one entry for each time it is asked.
    statuses: RefCell<Vec<&'static str>>,
    /// The folders the last status named.
    asked: RefCell<Vec<String>>,
}

impl StandInGit {
    fn clean() -> Self {
        return Self::answering(vec!["", ""]);
    }

    fn answering(statuses: Vec<&'static str>) -> Self {
        return Self {
            statuses: RefCell::new(statuses),
            asked: RefCell::new(Vec::new()),
        };
    }
}

impl GitQueries for StandInGit {
    fn query(
        &self,
        _root: &str,
        args: &[&str],
    ) -> GitQueryOutcome {
        let stdout: String = if args.first() == Some(&"status") {
            *self.asked.borrow_mut() = args.iter().map(|word| return String::from(*word)).collect();
            String::from(self.statuses.borrow_mut().remove(0))
        } else {
            format!("{HEAD}\n")
        };
        return GitQueryOutcome {
            status: 0,
            stdout,
        };
    }
}

/// Cargo and Podman that compile nothing.
struct StandInCommands {
    root: PathBuf,
    /// The status the container build of the program ends with.
    build_status: i32,
    /// Whether the real cargo answers `cargo metadata`.
    real_metadata: bool,
    ran: Vec<Vec<String>>,
}

impl StandInCommands {
    fn new(root: &Path) -> Self {
        return Self {
            root: root.to_path_buf(),
            build_status: 0,
            real_metadata: false,
            ran: Vec::new(),
        };
    }

    fn programs_run(&self) -> Vec<String> {
        return self
            .ran
            .iter()
            .map(|words| return words[..2].join(" "))
            .collect();
    }
}

impl GateCommandRunner for StandInCommands {
    fn run_gate(
        &mut self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        let mut words: Vec<String> = vec![String::from(request.program)];
        words.extend(request.args.iter().cloned());
        self.ran.push(words);
        if request.program == "cargo" && self.real_metadata {
            return PlainGateCommands::new().run_gate(request);
        }
        let mut answer = GateCommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
        if request.program == "cargo" {
            // A stand-in of `cargo metadata`: one local package and one from a registry.
            let manifest: PathBuf = self.root.join(PROGRAM_CRATE_FOLDER).join("Cargo.toml");
            answer.stdout = format!(
                "{{\"packages\":[{{\"source\":null,\"manifest_path\":{}}},{{\"source\":\"registry+made-up\",\"manifest_path\":\"/elsewhere/Cargo.toml\"}}]}}",
                serde_json::Value::from(manifest.to_string_lossy().as_ref())
            );
        }
        if request.args.first().map(String::as_str) == Some("run") {
            answer.status = self.build_status;
            if self.build_status == 0 {
                let output = self
                    .root
                    .join(PROGRAM_CRATE_FOLDER)
                    .join("target/ready-built-for-the-rented-machine/debug");
                std::fs::create_dir_all(&output).expect("output folder");
                std::fs::write(output.join(PROGRAM_NAME), "program").expect("program file");
            } else {
                answer.stderr = String::from("error: stand-in compiler failure\n");
            }
        }
        return answer;
    }
}

fn outcome_of(
    git: &StandInGit,
    commands: &mut StandInCommands,
    checked_commit: Option<&str>,
) -> ReadyProgram {
    let root: PathBuf = commands.root.clone();
    return ready_program_of(
        git,
        commands,
        &ReadyProgramInputs {
            root: &root,
            checked_commit,
            cargo_home: Path::new("/made-up/cargo"),
            toolchain_sysroot: "/made-up/toolchain",
            container_name: "made-up-container",
        },
    );
}

fn reason_of(outcome: ReadyProgram) -> String {
    return match outcome {
        ReadyProgram::NotBuilt {
            reason,
            ..
        } => reason,
        ReadyProgram::Built {
            path,
            ..
        } => panic!("built at {}", path.display()),
    };
}

#[test]
fn the_commit_under_check_is_built_in_the_machines_release_at_the_machines_path() {
    let scratch = scratch_dir("ready-built");
    let mut commands = StandInCommands::new(scratch.path());
    let outcome = outcome_of(&StandInGit::clean(), &mut commands, Some(HEAD));
    let ReadyProgram::Built {
        path,
        ..
    } = outcome
    else {
        panic!("not built: {outcome:?}");
    };
    assert!(path.ends_with(PROGRAM_NAME), "{}", path.display());
    assert_eq!(
        commands.programs_run(),
        ["cargo metadata", "podman build", "podman run"]
    );
    let run: &Vec<String> = &commands.ran[2];
    let mount = format!(
        "--volume={}:/home/ubuntu/git-policy-cli-rented/repository:ro",
        scratch.path().display()
    );
    assert!(run.contains(&mount), "{run:?}");
    assert!(run.contains(&String::from("--volume=/made-up/toolchain:/toolchain:ro")));
    let containerfile = std::fs::read_to_string(
        scratch
            .path()
            .join(PROGRAM_CRATE_FOLDER)
            .join("target/ready-built-for-the-rented-machine/image/Containerfile"),
    )
    .expect("containerfile");
    assert!(containerfile.starts_with("FROM docker.io/library/ubuntu:24.04\n"));
}

#[test]
fn another_commit_than_the_one_under_check_is_not_built() {
    let scratch = scratch_dir("ready-other-commit");
    let mut commands = StandInCommands::new(scratch.path());
    let reason = reason_of(outcome_of(
        &StandInGit::clean(),
        &mut commands,
        Some("made-up-other"),
    ));
    assert_eq!(
        reason,
        format!(
            "the tree here is at commit {HEAD} and not at made-up-other, the commit under check"
        )
    );
    assert_eq!(commands.programs_run(), ["cargo metadata"]);
}

#[test]
fn a_tree_with_changes_in_the_programs_packages_is_not_built() {
    let scratch = scratch_dir("ready-changed");
    let mut commands = StandInCommands::new(scratch.path());
    let git = StandInGit::answering(vec![
        " M package/git-policy/cli.container-tests/src/lib.rs\n",
    ]);
    let reason = reason_of(outcome_of(&git, &mut commands, Some(HEAD)));
    assert!(
        reason.contains("has changes in the program's packages"),
        "{reason}"
    );
    assert!(reason.contains("src/lib.rs"), "{reason}");
    assert_eq!(commands.programs_run(), ["cargo metadata"]);
    assert_eq!(
        git.asked.borrow()[3..],
        ["--", ".cargo", PROGRAM_CRATE_FOLDER]
    );
}

#[test]
fn a_tree_edited_during_the_build_does_not_hand_its_program_over() {
    let scratch = scratch_dir("ready-edited");
    let mut commands = StandInCommands::new(scratch.path());
    let git = StandInGit::answering(vec![
        "",
        "?? package/git-policy/cli.container-tests/src/new.rs\n",
    ]);
    let reason = reason_of(outcome_of(&git, &mut commands, None));
    assert!(reason.contains("src/new.rs"), "{reason}");
}

#[test]
fn a_failed_build_says_what_the_compiler_said() {
    let scratch = scratch_dir("ready-failed");
    let mut commands = StandInCommands::new(scratch.path());
    commands.build_status = 101;
    let reason = reason_of(outcome_of(&StandInGit::clean(), &mut commands, Some(HEAD)));
    assert!(
        reason.starts_with("building the program failed with status 101"),
        "{reason}"
    );
    assert!(reason.contains("stand-in compiler failure"), "{reason}");
}

#[test]
fn every_local_package_cargo_names_is_asked_of_git() {
    let repository: &Path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository holds this package");
    let scratch = scratch_dir("ready-real-metadata");
    let mut commands = StandInCommands::new(repository);
    commands.real_metadata = true;
    let git = StandInGit::answering(vec![" M made-up\n"]);
    let _refused = ready_program_of(
        &git,
        &mut commands,
        &ReadyProgramInputs {
            root: repository,
            checked_commit: None,
            cargo_home: scratch.path(),
            toolchain_sysroot: "/made-up/toolchain",
            container_name: "made-up-container",
        },
    );
    let asked = git.asked.borrow();
    for folder in [
        PROGRAM_CRATE_FOLDER,
        "package/git-policy/cli",
        "package/starting-and-watching-programs/core-rust",
        "package/mutation-test/cli-cargo-mutants",
    ] {
        assert!(
            asked.iter().any(|word| return word == folder),
            "{folder}: {asked:?}"
        );
    }
}

/// One gate call over the stand-in machine.
fn gate_call_of(
    scratch: &Path,
    machine: &mut FakeMachine,
    source: RentedCommitSource,
    console: &mut RecordingConsole,
) -> i32 {
    machine.pull_files.insert(
        String::from("rented-gate.log"),
        String::from("1796091001 PID NAMESPACE CONTROLS RAN: 4 of 4\n"),
    );
    machine
        .pull_files
        .insert(String::from("rented-samples.txt"), String::new());
    machine.pull_files.insert(
        String::from("rented-timeline.log"),
        String::from("1796091000 program-start\n1796091007 gate-start\n"),
    );
    machine.pull_files.insert(
        String::from("rented-checks.log"),
        String::from("1796091005 CHECKS-END: test.unit 0\n1796091005 CHECKS-END: lint.types 0\n"),
    );
    let call = RemoteGateCall {
        argv: ["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"]
            .into_iter()
            .map(String::from)
            .collect(),
        root: scratch.join("root"),
        log_dir: scratch.join("logs"),
        commit_source: Some(source),
        environment: RemoteGateEnvironment {
            backend_env: None,
            ovh_flavor_env: None,
            provider_records_directory: scratch.join("provider-records"),
        },
    };
    return remote_gate_main(machine, &call, console).expect("gate returns");
}

fn fetch_source() -> RentedCommitSource {
    return RentedCommitSource::Fetch {
        fetched: RentedFetchedCommit {
            commit: String::from(HEAD),
            remote_url: String::from("https://example.invalid/made-up.git"),
        },
    };
}

fn built_at(path: &str) -> ReadyProgram {
    return ReadyProgram::Built {
        path: PathBuf::from(path),
        build_seconds: 165,
    };
}

#[test]
fn a_ready_program_is_started_beside_the_machine_copied_and_given_to_the_script() {
    let scratch = scratch_dir("ready-gate");
    let mut machine = FakeMachine {
        program: built_at("/made-up/program"),
        ..FakeMachine::default()
    };
    // The clock: the script is wanted at 10 s, the build ends at 12 s, the copy at 15 s.
    let mut console = RecordingConsole::new(vec![10_000, 12_000, 15_000], 0);
    gate_call_of(scratch.path(), &mut machine, fetch_source(), &mut console);
    let calls = machine.calls.borrow();
    let at = |step: &str| return calls.order.iter().position(|one| return one == step);
    assert!(
        at("start-program-build") < at("make-machine"),
        "{:?}",
        calls.order
    );
    assert_eq!(calls.program_builds[0].1.as_deref(), Some(HEAD));
    let push = calls
        .host_commands
        .iter()
        .find(|request| return request.args.iter().any(|word| return word == "push"))
        .expect("the program is pushed");
    assert!(push.args.contains(&String::from("/made-up/program")));
    let ready = calls.ready_programs[0]
        .as_deref()
        .expect("the script gets the copy");
    assert!(ready.ends_with(PROGRAM_NAME), "{ready}");
    for line in [
        "gate program: the build here took 165 s",
        "gate program: the copy to the machine took 3 s",
        "gate program: the first stage waited 12 s for it: 2 s for the build here to end, 3 s for the copy, 7 s on the machine",
    ] {
        assert!(
            console.stdout.contains(&String::from(line)),
            "{:?}",
            console.stdout
        );
    }
}

#[test]
fn a_program_not_built_here_is_said_once_and_left_to_the_machine() {
    let scratch = scratch_dir("ready-not-built");
    let mut machine = FakeMachine::default();
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let source = RentedCommitSource::Push {
        reason: String::from("made up"),
    };
    gate_call_of(scratch.path(), &mut machine, source, &mut console);
    let calls = machine.calls.borrow();
    assert_eq!(calls.program_builds[0].1, None);
    assert_eq!(calls.ready_programs, [None]);
    let said = console
        .stderr
        .iter()
        .filter(|line| return line.contains("the machine builds the gate program itself"))
        .collect::<Vec<_>>();
    assert_eq!(
        said,
        [
            "git-policy rented gate: the machine builds the gate program itself, because this stand-in builds no program"
        ]
    );
}

#[test]
fn a_failed_copy_is_said_and_left_to_the_machine() {
    let scratch = scratch_dir("ready-copy-failed");
    let mut machine = FakeMachine {
        program: built_at("/made-up/program"),
        push_status: 1,
        ..FakeMachine::default()
    };
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status = gate_call_of(scratch.path(), &mut machine, fetch_source(), &mut console);
    assert_eq!(status, 0, "{:?}", console.stderr);
    assert_eq!(machine.calls.borrow().ready_programs, [None]);
    assert!(console.stderr.iter().any(|line| {
        return line
            .ends_with("because copying it there failed with status 1: no route to the machine");
    }));
}

/// Run the script's program lines in bash,
/// with stand-ins of `runuser` and `cargo`,
/// and answer what was printed and what the gate log holds.
fn script_run(
    folder: &Path,
    ready_copy: Option<&str>,
) -> (String, String) {
    let crate_folder: PathBuf = folder.join("cli");
    std::fs::create_dir_all(&crate_folder).expect("crate folder");
    let log: PathBuf = folder.join("gate.log");
    let mut script: Vec<String> = vec![
        String::from("set -eu"),
        String::from("set -o pipefail"),
        // `runuser --user ubuntu -- words` runs the words as this account.
        String::from("runuser() { shift 3; \"$@\"; }"),
        String::from("cargo() { echo \"MACHINE BUILDS: $*\"; }"),
    ];
    script.extend(gate_program_lines_of(ready_copy, &log.to_string_lossy()));
    script.push(String::from("echo \"RUNS $gate_program\""));
    let ran = Command::new("bash")
        .arg("-c")
        .arg(script.join("\n"))
        .current_dir(&crate_folder)
        .output()
        .expect("bash runs");
    assert!(ran.status.success(), "{ran:?}");
    return (
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        std::fs::read_to_string(log).unwrap_or_default(),
    );
}

const MACHINES_BUILD: &str = "MACHINE BUILDS: build --locked --manifest-path ../cli.container-tests/Cargo.toml --bin run_remote_verification_program";

#[test]
fn a_copy_that_starts_is_run_and_nothing_is_compiled() {
    let scratch = scratch_dir("script-starts");
    let copy: PathBuf = scratch.path().join("copy");
    std::fs::copy("/usr/bin/true", &copy).expect("a program that starts");
    let (printed, log) = script_run(scratch.path(), Some(&copy.to_string_lossy()));
    assert!(
        printed.contains(
            "RUNS ../cli.container-tests/target/ready-built/run_remote_verification_program"
        ),
        "{printed}"
    );
    assert!(!printed.contains("MACHINE BUILDS"), "{printed}");
    assert_eq!(log, "");
}

#[test]
fn a_copy_that_does_not_start_is_replaced_by_the_machines_build_and_the_log_says_why() {
    let scratch = scratch_dir("script-does-not-start");
    let copy: PathBuf = scratch.path().join("copy");
    // Not a program of any machine: a header cut off after its first bytes.
    std::fs::write(&copy, b"\x7fELF\x02\x01\x01\x00cut off")
        .expect("a program that does not start");
    let (printed, log) = script_run(scratch.path(), Some(&copy.to_string_lossy()));
    assert!(printed.contains(MACHINES_BUILD), "{printed}");
    assert!(
        printed
            .contains("RUNS ../cli.container-tests/target/debug/run_remote_verification_program"),
        "{printed}"
    );
    assert!(
        log.contains("the machine builds the gate program itself, because the program built where the gate was started does not start here: "),
        "{log}"
    );
    assert_eq!(log.lines().count(), 1, "{log}");
}

#[test]
fn a_copy_that_never_arrived_is_replaced_by_the_machines_build() {
    let scratch = scratch_dir("script-no-copy");
    let missing: PathBuf = scratch.path().join("never-pushed");
    let (printed, log) = script_run(scratch.path(), Some(&missing.to_string_lossy()));
    assert!(printed.contains(MACHINES_BUILD), "{printed}");
    assert!(log.contains("does not start here"), "{log}");
}

#[test]
fn with_no_copy_the_machine_builds_as_before() {
    let scratch = scratch_dir("script-no-ready-program");
    let (printed, log) = script_run(scratch.path(), None);
    assert!(printed.contains(MACHINES_BUILD), "{printed}");
    assert_eq!(log, "");
}
