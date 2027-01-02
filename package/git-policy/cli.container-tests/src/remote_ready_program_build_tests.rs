//! Sidecar tests of the program's build on the computer the gate is started on.
//! Both of its containers are started through a recorded command runner,
//! so no container runs.

/// Import the build and its bounds.
use super::*;
/// Import the ordered environment map the disk-weight switch is set in.
use std::collections::BTreeMap;
/// Import the disk-weight switch and the two weight words its arguments carry.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    LOWEST_DISK_WEIGHT,
};
/// Import the gate's image-build memory and its process count for a number of processors.
use crate::container_image_gate_limits::{
    GATE_BUILD_MEMORY,
    processes_for_test_threads,
};
/// Import the processors the build may use.
use crate::remote_ready_program_build_bounds::PROGRAM_BUILD_CPUS;

/// A Git that answers one commit and a tree without changes.
struct CleanTree;

/// Answer the two questions the build asks.
impl GitQueries for CleanTree {
    /// The commit for `rev-parse`,
    /// nothing for `status`.
    fn query(
        &self,
        _root: &str,
        args: &[&str],
    ) -> GitQueryOutcome {
        let stdout: &str = if args.first() == Some(&"rev-parse") {
            "a-commit\n"
        } else {
            ""
        };
        return GitQueryOutcome {
            status: 0,
            stdout: String::from(stdout),
        };
    }
}

/// A runner that records every command line and answers each with success,
/// except the one it is told to fail.
struct RecordedCommands {
    /// The program and words of each command,
    /// in the order they were started.
    lines: Vec<Vec<String>>,
    /// The Podman verb that fails,
    /// its status and what it wrote to standard error.
    failure: Option<(&'static str, i32, &'static str)>,
}

/// Record and answer.
impl GateCommandRunner for RecordedCommands {
    /// Keep the line and answer an empty list of packages,
    /// which is what `cargo metadata` is asked for.
    fn run_gate(
        &mut self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        let mut line: Vec<String> = vec![String::from(request.program)];
        line.extend(request.args.iter().cloned());
        self.lines.push(line);
        if let Some((verb, status, stderr)) = self.failure
            && request.program == "podman"
            && request.args[0] == verb
        {
            return GateCommandOutcome {
                status,
                stdout: String::new(),
                stderr: String::from(stderr),
                timed_out: false,
                problem: None,
            };
        }
        return GateCommandOutcome {
            status: 0,
            stdout: String::from("{\"packages\":[]}"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

/// Build a clean tree through `commands`.
fn build_through(commands: &mut RecordedCommands) -> ReadyProgram {
    // The test program itself stands in the build directory, which is where this package's tests may write.
    let program: PathBuf = std::env::current_exe().expect("the running test program");
    let build_directory: &Path = program.parent().expect("the program's folder");
    let root: tempfile::TempDir =
        tempfile::tempdir_in(build_directory).expect("a disposable repository folder");
    return ready_program_of(
        &CleanTree,
        commands,
        &ReadyProgramInputs {
            root: root.path(),
            checked_commit: None,
            cargo_home: root.path(),
            toolchain_sysroot: "/toolchain-of-the-test",
            container_name: "a-container-of-the-test",
        },
    );
}

/// Every command line the build of a clean tree starts.
fn started_lines() -> Vec<Vec<String>> {
    let mut commands: RecordedCommands = RecordedCommands {
        lines: Vec::new(),
        failure: None,
    };
    build_through(&mut commands);
    return commands.lines;
}

/// The reason the machine builds the program itself,
/// when the Podman command of `verb` fails this way.
fn reason_of_failed(
    verb: &'static str,
    status: i32,
    stderr: &'static str,
) -> String {
    let mut commands: RecordedCommands = RecordedCommands {
        lines: Vec::new(),
        failure: Some((verb, status, stderr)),
    };
    let ReadyProgram::NotBuilt {
        reason,
        ..
    } = build_through(&mut commands)
    else {
        panic!("a failed build is not built");
    };
    return reason;
}

/// The one line that starts `podman` with this verb.
fn podman_line<'lines>(
    lines: &'lines [Vec<String>],
    verb: &str,
) -> &'lines [String] {
    let found: Vec<&Vec<String>> = lines
        .iter()
        .filter(|line| return line[0] == "podman" && line[1] == verb)
        .collect();
    assert_eq!(found.len(), 1, "one podman {verb} line: {lines:?}");
    return found[0].as_slice();
}

/// Whether `words` stand in `line`,
/// one after another.
fn holds(
    line: &[String],
    words: &[String],
) -> bool {
    return line
        .windows(words.len())
        .any(|window| return window == words);
}

/// The image build and the program build both carry their bounds,
/// before the words that end their options.
#[test]
fn both_containers_of_the_program_build_carry_their_bounds() {
    let lines: Vec<Vec<String>> = started_lines();
    let image: &[String] = podman_line(&lines, "build");
    let run: &[String] = podman_line(&lines, "run");
    let memory: String = format!("--memory={GATE_BUILD_MEMORY}");

    let build_words: Vec<String> = build_limit_arguments(&build_bounds());
    assert_eq!(build_words[0], memory);
    assert!(holds(image, &build_words), "{image:?}");

    let environment: BTreeMap<String, String> = BTreeMap::from([(
        String::from(DISK_WEIGHT_SWITCH),
        String::from(DISK_WEIGHT_OFF),
    )]);
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let run_words: Vec<String> = run_limit_arguments(&build_bounds(), true, &mut options);
    let processes: u64 = processes_for_test_threads(f64::from(PROGRAM_BUILD_CPUS));
    assert_eq!(
        run_words[..3],
        [
            memory,
            format!("--cpus={PROGRAM_BUILD_CPUS}"),
            format!("--pids-limit={processes}"),
        ]
    );
    assert!(holds(run, &run_words), "{run:?}");
    let weight: String = format!("--blkio-weight={LOWEST_DISK_WEIGHT}");
    let conf: String = format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}");
    assert_eq!(run.contains(&weight), run.contains(&conf), "{run:?}");
    // A word after the image belongs to the program in the container, not to podman.
    let image_at: usize = run
        .iter()
        .position(|word| return word == BUILD_IMAGE)
        .expect("the run names its image");
    assert!(holds(&run[..image_at], &run_words), "{run:?}");
}

/// A container that was killed,
/// status 137,
/// gives up with a reason naming the memory bound.
#[test]
fn a_build_whose_container_was_killed_says_it_was_ended_at_its_memory_bound() {
    assert_eq!(
        reason_of_failed("run", 137, ""),
        format!(
            "building the program ended because its container was killed (status 137): it met its memory bound of {GATE_BUILD_MEMORY}, or this computer ran out of memory"
        )
    );
}

/// Cargo outlives a compiler the kernel kills,
/// and ends with its own status.
#[test]
fn a_build_whose_compiler_was_killed_says_it_was_ended_at_its_memory_bound() {
    // Cargo's words from a build of this program under a 700 MiB bound on 2026-12-24.
    let said: &str = "error: could not compile `syn` (lib)\n\nCaused by:\n  process didn't exit successfully: `rustc` (signal: 9, SIGKILL: kill)\n";
    assert_eq!(
        reason_of_failed("run", 101, said),
        format!(
            "building the program ended because a compiler in it was killed (status 101): it met its memory bound of {GATE_BUILD_MEMORY}, or this computer ran out of memory"
        )
    );
}

/// An image build whose step is killed answers status 1.
#[test]
fn an_image_build_that_was_killed_says_it_was_ended_at_its_memory_bound() {
    // Podman 6.2.1's words from a build step killed under a 64 MiB bound on 2026-12-24.
    let said: &str = "container exited on killed\nError: building at STEP \"RUN exec tail /dev/zero\": while running runtime: exit status 1\n";
    assert_eq!(
        reason_of_failed("build", 1, said),
        format!(
            "making the build image ended because a step of it was killed (status 1): it met its memory bound of {GATE_BUILD_MEMORY}, or this computer ran out of memory"
        )
    );
}

/// A compile error is not called a memory bound.
#[test]
fn a_build_that_failed_for_another_reason_keeps_the_compilers_words() {
    let reason: String = reason_of_failed("run", 101, "error[E0425]: cannot find value `absent`\n");
    assert_eq!(
        reason,
        "building the program failed with status 101: error[E0425]: cannot find value `absent`"
    );
}
