//! Sidecar tests of the program's build on the computer the gate is started on.
//! Both of its containers are started through a recorded command runner,
//! so no container runs.

/// Import the build and its bounds.
use super::*;
/// Import the gate's image-build memory and its process count for a number of processors.
use crate::container_image_gate_limits::{
    GATE_BUILD_MEMORY,
    processes_for_test_threads,
};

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

/// A runner that records every command line and answers each with success.
struct RecordedCommands {
    /// The program and words of each command,
    /// in the order they were started.
    lines: Vec<Vec<String>>,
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
        return GateCommandOutcome {
            status: 0,
            stdout: String::from("{\"packages\":[]}"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

/// Every command line the build of a clean tree starts.
fn started_lines() -> Vec<Vec<String>> {
    // The test program itself stands in the build directory, which is where this package's tests may write.
    let program: PathBuf = std::env::current_exe().expect("the running test program");
    let build_directory: &Path = program.parent().expect("the program's folder");
    let root: tempfile::TempDir =
        tempfile::tempdir_in(build_directory).expect("a disposable repository folder");
    let mut commands: RecordedCommands = RecordedCommands {
        lines: Vec::new(),
    };
    ready_program_of(
        &CleanTree,
        &mut commands,
        &ReadyProgramInputs {
            root: root.path(),
            checked_commit: None,
            cargo_home: root.path(),
            toolchain_sysroot: "/toolchain-of-the-test",
            container_name: "a-container-of-the-test",
        },
    );
    return commands.lines;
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

    let run_words: Vec<String> =
        run_limit_arguments(&build_bounds(), true, &mut DiskWeightOptions::default());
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
    // A word after the image belongs to the program in the container, not to podman.
    let image_at: usize = run
        .iter()
        .position(|word| return word == BUILD_IMAGE)
        .expect("the run names its image");
    assert!(holds(&run[..image_at], &run_words), "{run:?}");
}
