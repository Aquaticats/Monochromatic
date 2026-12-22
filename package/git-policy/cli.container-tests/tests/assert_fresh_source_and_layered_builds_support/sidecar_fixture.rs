//! What:
//!  Materializes a committed sidecar fixture crate under a disposable package,
//!  generates its lock offline and runs the Rust sidecar compile check in an isolated child test process.
//! Why:
//!  the check inherits its Cargo environment,
//!  so a child process with its own HOME,
//!  CARGO_HOME and PATH gives real Cargo an isolated cache without changing test process state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await sidecarCompileProblems({ packageDirectory });
//! ```

/// Import ordered maps for the child test environment.
///
/// What:
///     `BTreeMap` owns the environment keys in stable order;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the child process receives the same isolated environment Cargo commands use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Object.entries(environment)
/// ```
use std::collections::BTreeMap;

/// Import file system calls for materializing the fixture tree.
///
/// What:
///     `fs::read_dir` lists fixture entries and `fs::copy` copies each file;
///     its sibling `fs::create_dir_all` makes target folders.
/// Why:
///     committed fixture files carry a `.fixture` suffix and must land without it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await cp(source, target, { recursive: true });
/// ```
use std::fs;

/// Import path types.
///
/// What:
///     `Path` borrows fixture and package directories and `PathBuf` owns joined paths;
///     their sibling `String` would lose path joining.
/// Why:
///     the materialized package directory is passed to the sidecar check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packageDirectory = join(root, 'package/git-policy/cli');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import process construction and standard input selection for the child test.
///
/// What:
///     `Command` starts this test executable for one named test and `Stdio::null` gives it no input;
///     its sibling `Stdio::inherit` would share the parent's terminal input.
/// Why:
///     the child test must inherit the explicit environment and own no stream from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawnSync(process.execPath, ['--exact', testName], { env, stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import `Duration` for the child test's wait ceiling.
///
/// What:
///     `Duration` states the wait bound;
///     its sibling `u64` would leave the unit unnamed.
/// Why:
///     the bounded supervisor needs a duration and the child must not wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 120_000
/// ```
use std::time::Duration;

/// Import the scratch owner and Cargo program name.
///
/// What:
///     `CargoScratch` owns the disposable folders and `CARGO_PROGRAM_NAME` names `cargo`;
///     its sibling `cargo_environment` builds the isolated environment in the suite.
/// Why:
///     the parent prepares and locks the fixture inside that scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const crateDirectory = join(scratch.path, 'crate');
/// ```
use super::cargo_scratch::{
    CargoScratch,
    CARGO_PROGRAM_NAME,
};

/// Import the shared bounded supervisor for the child test process.
///
/// What:
///     `output_of_within_bound` starts the child and captures its streams under the deadline;
///     its sibling `Command::output` has no bound.
/// Why:
///     the child runs one Rust check and must end within a fixed wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './native-verification-process.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

use git_policy_cli_container_tests::sidecar_command_compile_problem::SidecarCompileProblem;
/// Import the ported sidecar compile check and command runner.
///
/// What:
///     `sidecar_compile_problems_with_program` runs Cargo check for every sidecar beside a package;
///     `run_command_in_environment` generates the fixture sidecar lock offline.
/// Why:
///     the control exercises the Rust port against real Cargo instead of the stand-in fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sidecarCompileProblems } from './native-sidecar-compile-check.ts';
/// ```
use git_policy_cli_container_tests::sidecar_command_compile_reader::sidecar_compile_problems_with_program;
use git_policy_cli_container_tests::source_snapshot_command::run_command_in_environment;

/// What:
///  `SIDECAR_PACKAGE_DIRECTORY_ENV` carries the prepared package directory to the child test.
/// Why:
///  the child runs only the named sidecar control and reads the same fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sidecarPackageDirectoryEnv = 'ASSERT_FRESH_SIDECAR_PACKAGE_DIRECTORY';
/// ```
pub const SIDECAR_PACKAGE_DIRECTORY_ENV: &str = "ASSERT_FRESH_SIDECAR_PACKAGE_DIRECTORY";

/// What:
///  `SIDECAR_CHILD_DEADLINE_SECONDS` is the bound on the child test's tiny real-Cargo check.
/// Why:
///  a tiny dependency-free sidecar compiles in under a second here,
///  and two minutes covers a loaded host while ending a stuck process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 120_000;
/// ```
const SIDECAR_CHILD_DEADLINE_SECONDS: u64 = 120;

/// What:
///  `fixture_tree_root` names the committed sidecar fixture crates folder.
/// Why:
///  nextest may run from another directory,
///  so the fixture path is crate-relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, '..', 'fixtures', 'check-sidecar-programs', 'crates')
/// ```
fn fixture_tree_root() -> PathBuf {
    // `path` joins the crate manifest directory with the committed sidecar crate folder.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("check-sidecar-programs")
        .join("crates");
    return path;
}

/// What:
///  `copy_fixture_tree` recursively copies one fixture crate,
///  stripping the `.fixture` suffix from every file name.
/// Why:
///  the committed fixture keeps its files out of Cargo packages while the disposable tree holds real names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyTree(source, target) {
///   for (const entry of await readdir(source, { withFileTypes: true })) {
///     if (entry.isDirectory()) await copyTree(join(source, entry.name), join(target, entry.name));
///     else await copyFile(join(source, entry.name), join(target, entry.name.replace(/\.fixture$/, '')));
///   }
/// }
/// ```
fn copy_fixture_tree(
    source: &Path,
    target: &Path,
) {
    fs::create_dir_all(target).expect("sidecar fixture target folder exists");
    // `entries` lists one fixture folder's children.
    let entries = fs::read_dir(source).expect("sidecar fixture folder is readable");
    for entry_result in entries {
        // `entry` is one child directory entry.
        let entry = entry_result.expect("sidecar fixture entry is readable");
        // `file_name` is the child's name as owned text.
        let file_name: String = entry.file_name().to_string_lossy().into_owned();
        // `source_path` is the child's full fixture path.
        let source_path: PathBuf = entry.path();
        // A directory recurses with its own name.
        if entry
            .file_type()
            .expect("sidecar fixture entry type is readable")
            .is_dir()
        {
            copy_fixture_tree(source_path.as_path(), target.join(&file_name).as_path());
            continue;
        }
        // `stripped` is the materialized name without the committed `.fixture` suffix.
        let Some(stripped) = file_name.strip_suffix(".fixture") else {
            panic!("committed sidecar fixture file {file_name} lacks .fixture suffix");
        };
        fs::copy(source_path.as_path(), target.join(stripped))
            .expect("sidecar fixture file is copied");
    }
}

/// What:
///  `materialize_sidecar_fixture` copies named fixture tree under a disposable package
///  and generates the sidecar crate's lock with real Cargo offline.
/// Why:
///  the sidecar check runs `cargo check --locked --offline`,
///  which needs Cargo's own lock file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyFixtureTree(sourceTree, target);
/// await runCommand({ command: 'cargo', args: ['generate-lockfile', '--offline'], cwd: sidecar, env: environment });
/// ```
pub fn materialize_sidecar_fixture(
    scratch: &CargoScratch,
    tree_name: &str,
    environment: &BTreeMap<String, String>,
) -> PathBuf {
    // `source_tree` is the committed fixture crate tree to copy.
    let source_tree: PathBuf = fixture_tree_root().join(tree_name);
    // `target_tree` is the disposable package/git-policy folder holding subject and sidecar.
    let target_tree: PathBuf = scratch.root.join("sidecar").join("package/git-policy");
    copy_fixture_tree(source_tree.as_path(), target_tree.as_path());
    // `sidecar_directory` is the sibling sidecar crate whose lock is generated.
    let sidecar_directory: PathBuf = target_tree.join("cli.fuzz");
    // `lock_arguments` asks real Cargo for the offline lock file.
    let lock_arguments: [String; 2] =
        [String::from("generate-lockfile"), String::from("--offline")];
    let _locked = run_command_in_environment(
        Path::new(CARGO_PROGRAM_NAME),
        CARGO_PROGRAM_NAME,
        lock_arguments.as_slice(),
        sidecar_directory.as_path(),
        Some(environment),
    )
    .expect("sidecar fixture lock is generated offline");
    return target_tree.join("cli");
}

/// What:
///  `run_sidecar_child_test` runs one named test of this binary in a child with the isolated environment.
/// Why:
///  the sidecar check inherits Cargo variables,
///  so the child gives it disposable HOME and CARGO_HOME.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(process.execPath, ['--exact', testName], { env: { ...environment, [ENV]: packageDirectory } });
/// ```
pub fn run_sidecar_child_test(
    test_name: &str,
    package_directory: &Path,
    environment: &BTreeMap<String, String>,
) {
    // `executable` is this integration test binary running itself for one named test.
    let executable: PathBuf = std::env::current_exe().expect("test executable path is available");
    // `command` starts the child with no inherited environment and null input.
    let mut command: Command = Command::new(executable);
    command.args(["--exact", test_name, "--nocapture"]);
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    command.env(SIDECAR_PACKAGE_DIRECTORY_ENV, package_directory.as_os_str());
    command.stdin(Stdio::null());
    // `output` is the child's captured ending and streams under the wait bound.
    let output = output_of_within_bound(
        &mut command,
        Duration::from_secs(SIDECAR_CHILD_DEADLINE_SECONDS),
    )
    .expect("isolated sidecar child test finishes");
    // `stdout` and `stderr` decode both captured streams for failure text and TRV checks.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "child test {test_name} failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains(test_name),
        "child test output must name {test_name}\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("1 passed"),
        "child test must report one passed test\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// What:
///  `assert_compiling_sidecar_accepted` checks the Rust compile check reports no problem for a green sidecar.
/// Why:
///  real Cargo exit zero must leave the report empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const problems = await sidecarCompileProblems({ packageDirectory });
/// expect(problems).toEqual([]);
/// ```
pub fn assert_compiling_sidecar_accepted(package_directory: &Path) {
    // `problems` is every sidecar real Cargo refused beside the package.
    let problems: Vec<SidecarCompileProblem> =
        sidecar_compile_problems_with_program(package_directory, Path::new(CARGO_PROGRAM_NAME))
            .expect("sidecar compile check runs");
    assert!(
        problems.is_empty(),
        "compiling sidecar must report no problem: {problems:?}"
    );
}

/// What:
///  `assert_broken_sidecar_reported` checks the Rust compile check reports one sidecar
///  with Cargo's first error line for a broken fixture crate.
/// Why:
///  real Cargo exit 101 must become one problem naming `cli.fuzz` and an error line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const problems = await sidecarCompileProblems({ packageDirectory });
/// expect(problems).toHaveLength(1);
/// expect(problems[0].sidecar).toBe('cli.fuzz');
/// expect(problems[0].refusal).toMatch(/^error/);
/// ```
pub fn assert_broken_sidecar_reported(package_directory: &Path) {
    // `problems` is every sidecar real Cargo refused beside the package.
    let problems: Vec<SidecarCompileProblem> =
        sidecar_compile_problems_with_program(package_directory, Path::new(CARGO_PROGRAM_NAME))
            .expect("sidecar compile check runs");
    assert_eq!(
        problems.len(),
        1,
        "broken sidecar must report one problem: {problems:?}"
    );
    // `problem` borrows the one reported sidecar refusal.
    let problem: &SidecarCompileProblem = &problems[0];
    assert_eq!(problem.sidecar, "cli.fuzz");
    // `expected_directory` is the sibling sidecar directory beside the subject package.
    let expected_directory: PathBuf = package_directory
        .parent()
        .expect("subject package has a parent directory")
        .join("cli.fuzz");
    assert_eq!(problem.directory, expected_directory);
    assert!(
        problem.refusal.starts_with("error"),
        "refusal must be Cargo's error line: {}",
        problem.refusal
    );
    assert!(
        !problem.refusal.contains('\n'),
        "refusal must be one line: {}",
        problem.refusal
    );
}
