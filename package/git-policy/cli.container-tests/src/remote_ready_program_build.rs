//! The gate's program,
//! built on the computer the gate is started on,
//! for the rented machine to run without compiling it.
//! The build runs in an Ubuntu 24.04 container:
//! its C library and compiler are the machine's own,
//! and the sources are mounted at the machine's own path,
//! which the program carries inside it (`env!("CARGO_MANIFEST_DIR")`).

/// Import the owned and borrowed path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` an owned one.
/// Why:
///     The inputs lend folders to the build and its answer keeps the built file's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the clock that cannot run backwards.
///
/// What:
///     `Instant` is a point on a monotonic clock;
///     its sibling `SystemTime` follows the wall clock and can jump.
/// Why:
///     The gate prints how long this build took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// Import the gate's limits at a stated processor count.
///
/// What:
///     `gate_limits_for_cpus` answers the bounds of the gate's three kinds of container
///     for a number of processors.
/// Why:
///     This build takes the gate's image-build memory bound and process floor,
///     so it invents no bound of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLimitsForCpus } from './container_image_gate_limits.ts';
/// ```
use crate::container_image_gate_limits::gate_limits_for_cpus;
/// Import the reader of the last lines of a command's output.
use crate::guest_script_step_ending::last_lines;
/// Import the bounded command runner and its request and answer.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
};
/// Import the folder the machine keeps the repository in.
use crate::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
/// Import the Git question and its answer.
use crate::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};
/// Import the record that says where the disk weight's support is looked up.
///
/// What:
///     `DiskWeightOptions` carries the environment and control-group folder to read;
///     its default reads this process's own.
/// Why:
///     The build runs on this computer,
///     so this computer's own kernel says whether the weight can be set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DiskWeightOptions } from '@monochromatic-dev/container-limit-core/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the limit values and the two writers of their Podman words.
///
/// What:
///     `ContainerLimits` is memory,
///     processors and processes;
///     `build_limit_arguments` words them for `podman build`,
///     which takes no process count and no disk weight,
///     and `run_limit_arguments` for a started container,
///     which takes all four.
/// Why:
///     Every container of the repository is bounded by these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildLimitArguments, runLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    run_limit_arguments,
};

/// The crate that holds the gate's program,
/// from the repository's top.
pub const PROGRAM_CRATE_FOLDER: &str = "package/git-policy/cli.container-tests";

/// The program's file name,
/// and its cargo binary name.
pub const PROGRAM_NAME: &str = "run_remote_verification_program";

/// Where this build writes,
/// from the crate's folder:
/// apart from `target/debug`,
/// which holds programs for this computer.
const BUILD_OUTPUT_FOLDER: &str = "target/ready-built-for-the-rented-machine";

/// The image the program is built in.
const BUILD_IMAGE: &str = "localhost/git-policy-rented-program-build:ubuntu-24.04";

/// What the image is made of:
/// the rented machine's own release plus the C compiler two dependencies need.
const BUILD_CONTAINERFILE: &str = "FROM docker.io/library/ubuntu:24.04\nRUN apt-get update && apt-get install --yes --no-install-recommends gcc libc6-dev\n";

/// How long the image or the program may take before it is given up.
/// The machine's own build took 561 s beside the checks' compiling
/// (gate `rg-r19`,
/// 2026-12-24),
/// and past this the machine builds it itself.
const BUILD_DEADLINE_MILLISECONDS: u64 = 1_200_000;

/// The processors the image build and the program build may use.
///
/// Measured on 2026-12-24 on the workstation (32 processors seen by the container,
/// a load average far above them),
/// one cold build each of the program at commit `fe410a4c917`.
/// Without bounds:
/// 133 s,
/// memory peak 8,474,652,672 bytes,
/// 305 processes.
/// With 8 processors and the memory and process bounds of `build_bounds`:
/// 168 s,
/// memory peak 4,689,813,504 bytes,
/// 149 processes,
/// and no memory or process bound was met.
/// The image build,
/// with no cached layer:
/// 466,116,608 bytes and 11 processes without bounds,
/// 467,140,608 bytes and 11 processes with them.
const PROGRAM_BUILD_CPUS: u32 = 8;

/// The bounds of both containers of this build:
/// the gate's image-build memory and its process floor at `PROGRAM_BUILD_CPUS`.
/// A build one of them ends answers `ReadyProgram::NotBuilt`,
/// and the rented machine compiles the program itself.
///
/// No `--memory-swap` is passed,
/// as no container of the gate passes one,
/// so Podman allows as much swap as memory.
/// The measured peak leaves close to half the memory free,
/// and swap is what lets this computer set aside the build's idle pages when its own memory runs short.
pub fn build_bounds() -> ContainerLimits {
    return gate_limits_for_cpus(PROGRAM_BUILD_CPUS).build_limits;
}

/// What the program's build came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadyProgram {
    /// The program stands at `path`.
    Built {
        /// The built file on this computer.
        path: PathBuf,
        /// How long the check and the build took.
        build_seconds: u64,
    },
    /// The machine has to build it,
    /// for `reason`.
    NotBuilt {
        /// One sentence for the gate's line.
        reason: String,
        /// How long was spent before giving up.
        build_seconds: u64,
    },
}

/// What one build is made from,
/// injected so a test names all of it.
pub struct ReadyProgramInputs<'inputs> {
    /// The repository's top folder here.
    pub root: &'inputs Path,
    /// The commit the gate checks,
    /// absent when the machine gets this tree itself.
    pub checked_commit: Option<&'inputs str>,
    /// Cargo's home,
    /// whose `registry` holds the crates.
    pub cargo_home: &'inputs Path,
    /// The folder of the repository's locked Rust toolchain.
    pub toolchain_sysroot: &'inputs str,
    /// The build container's name,
    /// so it can be removed.
    pub container_name: &'inputs str,
}

/// What a failed Podman command shows when the kernel killed it,
/// or a process in it,
/// for memory:
/// absent for every other failure.
///
/// The three signs were each produced on 2026-12-24 with a small memory bound.
/// The container's first process killed leaves status 137
/// (a `--timeout` that ran out leaves 255).
/// A compiler killed under cargo leaves status 101 and cargo's `signal: 9, SIGKILL`.
/// The command of an image build's step killed leaves status 1 and Podman's `container exited on killed`.
fn memory_kill_sign(
    status: i32,
    said: &str,
) -> Option<&'static str> {
    if status == 137 {
        return Some("its container was killed");
    }
    if said.contains("signal: 9, SIGKILL") {
        return Some("a compiler in it was killed");
    }
    if said.contains("container exited on killed") {
        return Some("a step of it was killed");
    }
    return None;
}

/// Run one command and answer its standard output,
/// or one line saying how it failed.
fn run_of(
    commands: &mut dyn GateCommandRunner,
    what: &str,
    program: &str,
    words: &[String],
) -> Result<String, String> {
    let ran: GateCommandOutcome = commands.run_gate(&GateCommandRequest {
        program,
        args: words,
        deadline_milliseconds: BUILD_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    });
    if ran.timed_out {
        return Err(format!(
            "{what} was still running after {} s",
            BUILD_DEADLINE_MILLISECONDS / 1_000
        ));
    }
    if let Some(problem) = ran.problem {
        return Err(format!("{what} could not be run: {problem}"));
    }
    if ran.status != 0 {
        let said: String = format!("{}\n{}", ran.stdout, ran.stderr);
        // Only the Podman commands run under a memory bound.
        if program == "podman"
            && let Some(sign) = memory_kill_sign(ran.status, said.as_str())
        {
            return Err(format!(
                "{what} was ended at its memory bound of {}: {sign} (status {})",
                build_bounds().memory,
                ran.status
            ));
        }
        return Err(format!(
            "{what} failed with status {}: {}",
            ran.status,
            last_lines(said.as_str()).join(" | ")
        ));
    }
    return Ok(ran.stdout);
}

/// Ask Git one thing,
/// refusing a question it did not answer.
fn git_answer_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    words: &[&str],
) -> Result<String, String> {
    let answer: GitQueryOutcome = git.query(root, words);
    if answer.status != 0 {
        return Err(format!(
            "git {} failed with status {}",
            words.join(" "),
            answer.status
        ));
    }
    return Ok(answer.stdout);
}

/// The sentence for a list of packages that cannot be read.
fn not_json(error: serde_json::Error) -> String {
    return format!("cargo's list of packages is not JSON: {error}");
}

/// The folder of one manifest,
/// from the repository's top,
/// absent when it does not lie under it.
fn folder_inside(
    root: &Path,
    manifest_path: &serde_json::Value,
) -> Option<String> {
    let folder: &Path = Path::new(manifest_path.as_str()?).parent()?;
    let inside: &Path = folder.strip_prefix(root).ok()?;
    return inside.to_str().map(String::from);
}

/// The folders whose files can change the program:
/// every local package cargo names,
/// and the repository's cargo settings.
fn program_folders_of(
    commands: &mut dyn GateCommandRunner,
    root: &Path,
) -> Result<Vec<String>, String> {
    let manifest: PathBuf = root.join(PROGRAM_CRATE_FOLDER).join("Cargo.toml");
    let words: Vec<String> = [
        "metadata",
        "--locked",
        "--offline",
        "--format-version=1",
        "--manifest-path",
    ]
    .into_iter()
    .map(String::from)
    .chain([manifest.to_string_lossy().into_owned()])
    .collect();
    let printed: String = run_of(commands, "reading the program's packages", "cargo", &words)?;
    let metadata: serde_json::Value = serde_json::from_str(printed.as_str()).map_err(not_json)?;
    let Some(packages) = metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
    else {
        return Err(String::from("cargo's list of packages names none"));
    };
    let mut folders: Vec<String> = vec![String::from(".cargo")];
    for package in packages {
        // A package from a registry has a source; a local one has none.
        if !package["source"].is_null() {
            continue;
        }
        let Some(inside) = folder_inside(root, &package["manifest_path"]) else {
            return Err(format!(
                "a local package of the program lies outside {}",
                root.display()
            ));
        };
        folders.push(inside);
    }
    return Ok(folders);
}

/// Refuse a tree that is not the commit under check in the program's folders.
fn refuse_another_tree<G: GitQueries + ?Sized>(
    git: &G,
    inputs: &ReadyProgramInputs<'_>,
    folders: &[String],
) -> Result<(), String> {
    let root: String = inputs.root.to_string_lossy().into_owned();
    if let Some(commit) = inputs.checked_commit {
        let head: String = git_answer_of(git, &root, &["rev-parse", "HEAD"])?;
        if head.trim() != commit {
            return Err(format!(
                "the tree here is at commit {} and not at {commit}, the commit under check",
                head.trim()
            ));
        }
    }
    let mut words: Vec<&str> = vec!["status", "--porcelain", "--untracked-files=all", "--"];
    words.extend(folders.iter().map(String::as_str));
    let changes: String = git_answer_of(git, &root, &words)?;
    if let Some(first) = changes.lines().next() {
        return Err(format!(
            "the tree here has changes in the program's packages ({} lines of git status, the first: {})",
            changes.lines().count(),
            first.trim()
        ));
    }
    return Ok(());
}

/// The words of the container run that compiles the program.
fn build_words_of(
    inputs: &ReadyProgramInputs<'_>,
    output: &Path,
) -> Vec<String> {
    let root: std::path::Display<'_> = inputs.root.display();
    // What: `default()` reads this process's own environment and control groups;
    //       `&mut` lends the record to be written to (a note when the weight is unsupported).
    // Why:  the disk weight is left out where this kernel cannot set it.
    //
    // In TS you'd write (pseudocode):
    // const limitWords = runLimitArguments({ limits: buildBounds(), withPidsLimit: true });
    let limit_words: Vec<String> =
        run_limit_arguments(&build_bounds(), true, &mut DiskWeightOptions::default());
    return [
        "run",
        "--rm",
        "--network=none",
        "--security-opt",
        "label=disable",
        "--name",
        inputs.container_name,
    ]
    .into_iter()
    .map(String::from)
    .chain(limit_words)
    .chain([
        format!("--timeout={}", BUILD_DEADLINE_MILLISECONDS / 1_000),
        format!("--volume={root}:{RENTED_REPOSITORY_DIR}:ro"),
        format!("--volume={}:/toolchain:ro", inputs.toolchain_sysroot),
        format!(
            "--volume={}:/cargo/registry:ro",
            inputs.cargo_home.join("registry").display()
        ),
        format!("--volume={}:/built", output.display()),
        String::from("--env=CARGO_HOME=/cargo"),
        String::from("--env=PATH=/toolchain/bin:/usr/sbin:/usr/bin:/sbin:/bin"),
        String::from("--env=CARGO_PROFILE_DEV_DEBUG=0"),
        format!("--workdir={RENTED_REPOSITORY_DIR}/{PROGRAM_CRATE_FOLDER}"),
        String::from(BUILD_IMAGE),
        String::from("cargo"),
        String::from("build"),
        String::from("--locked"),
        String::from("--offline"),
        String::from("--target-dir=/built"),
        format!("--bin={PROGRAM_NAME}"),
    ])
    .collect();
}

/// Lay down the file the build image is made from.
fn write_the_containerfile(
    folder: &Path,
    containerfile: &Path,
) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    return std::fs::write(containerfile, BUILD_CONTAINERFILE);
}

/// Check the tree,
/// build,
/// and check the tree again.
fn checked_build_of<G: GitQueries + ?Sized>(
    git: &G,
    commands: &mut dyn GateCommandRunner,
    inputs: &ReadyProgramInputs<'_>,
) -> Result<PathBuf, String> {
    let folders: Vec<String> = program_folders_of(commands, inputs.root)?;
    refuse_another_tree(git, inputs, &folders)?;
    let root: String = inputs.root.to_string_lossy().into_owned();
    let head_before: String = git_answer_of(git, &root, &["rev-parse", "HEAD"])?;
    let output: PathBuf = inputs
        .root
        .join(PROGRAM_CRATE_FOLDER)
        .join(BUILD_OUTPUT_FOLDER);
    let image_folder: PathBuf = output.join("image");
    let containerfile: PathBuf = image_folder.join("Containerfile");
    if let Err(error) = write_the_containerfile(&image_folder, &containerfile) {
        return Err(format!(
            "{} could not be written: {error}",
            containerfile.display()
        ));
    }
    let mut image_words: Vec<String> = vec![String::from("build")];
    image_words.extend(build_limit_arguments(&build_bounds()));
    image_words.extend([
        format!("--tag={BUILD_IMAGE}"),
        format!("--file={}", containerfile.display()),
        image_folder.to_string_lossy().into_owned(),
    ]);
    run_of(commands, "making the build image", "podman", &image_words)?;
    let words: Vec<String> = build_words_of(inputs, &output);
    run_of(commands, "building the program", "podman", &words)?;
    // A commit or an edit made while the compiler ran would be inside the program.
    refuse_another_tree(git, inputs, &folders)?;
    if git_answer_of(git, &root, &["rev-parse", "HEAD"])? != head_before {
        return Err(String::from(
            "the tree here moved to another commit during the build",
        ));
    }
    let program: PathBuf = output.join("debug").join(PROGRAM_NAME);
    if !program.is_file() {
        return Err(format!("the build left no file at {}", program.display()));
    }
    return Ok(program);
}

/// Build the gate's program here,
/// or say why the machine has to.
pub fn ready_program_of<G: GitQueries + ?Sized>(
    git: &G,
    commands: &mut dyn GateCommandRunner,
    inputs: &ReadyProgramInputs<'_>,
) -> ReadyProgram {
    let started: Instant = Instant::now();
    let outcome: Result<PathBuf, String> = checked_build_of(git, commands, inputs);
    let build_seconds: u64 = started.elapsed().as_secs();
    return match outcome {
        Ok(path) => ReadyProgram::Built {
            path,
            build_seconds,
        },
        Err(reason) => ReadyProgram::NotBuilt {
            reason,
            build_seconds,
        },
    };
}

/// The bounds of both containers,
/// asked of the recorded command lines.
#[cfg(test)]
#[path = "remote_ready_program_build_tests.rs"]
mod tests;
