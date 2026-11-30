//! What:
//! End-to-end tests of the built `search-shadow` binary:
//! it is started through a symlink named `rg`,
//! with a fake "real" `rg` script on PATH,
//! exactly as agents will meet it.
//! Why:
//! The unit tests prove the pieces.
//! Only a real process shows that the priority is applied and the exit codes are right
//! and the arguments arrive untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.integration.test.ts
//! const result = spawnSync(path.join(shadowDirectory, 'rg'), ['foo'], { env: { PATH } });
//! ```

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// `use std::fs;` imports the file-system module (write scripts / make links).
/// Why:
/// The fixtures are files in temporary directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text,
/// and `use std::os::unix::ffi::OsStringExt;` imports a trait that adds `OsString::from_vec`
/// (which builds one from raw bytes).
/// Why:
/// One test sends an argument that is not valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = Buffer.from([0xff]);
/// ```
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Command` (start a program) and `Output` (its result)
/// and `Stdio` (what its standard input is attached to).
use std::process::{
    Command,
    Output,
    Stdio,
};

/// Imports the exit code for a missing real tool and the priority level the shim uses.
use search_shadow::constants::NOT_FOUND_EXIT_CODE;
/// Imports the exit code for a real tool that was found but could not be started.
use search_shadow::constants::EXEC_FAILED_EXIT_CODE;
/// What:
/// `use search_shadow::constants::SHADOWED_NAMES;` imports the names the `link` subcommand shadows,
/// the same declaration that subcommand iterates.
/// Why:
/// The link assertions must cover every shadowed name,
/// so a name added to the source list cannot silently escape the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHADOWED_NAMES } from 'search_shadow/constants';
/// ```
use search_shadow::constants::SHADOWED_NAMES;
use search_shadow::priority::LOWEST_BEST_EFFORT_LEVEL;

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` pastes in at compile time
/// the path of the freshly built binary.
/// `env!` is a macro (the `!`) that reads a build-time variable Cargo sets for integration tests.
/// Why:
/// The tests must run the real binary and not a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `fn write_script(directory: &Path, name: &str, body: &str)` declares a helper that writes an executable shell
/// script into `directory`.
/// Why:
/// The fake "real" tool is a script that prints its arguments and its own disk priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScript(directory: string, name: string, body: string): void { ... }
/// ```
fn write_script(
    directory: &Path,
    name: &str,
    body: &str,
) {
    // What:     The shadow starts this script as the real tool.
    // Why:      A write descriptor this process held on it would be inherited by a child of
    //           another test thread, and the start would be refused with `ETXTBSY`
    //           (issue 6527), so a child process writes it.
    crate::through_a_child_process::write_program(
        directory.join(name).as_path(),
        format!("#!/bin/sh\n{body}\n").as_bytes(),
    );
}

/// A fake real `rg` that prints its arguments and the disk priority it runs with.
const REAL_RG_BODY: &str = "printf 'REAL %s\\n' \"$*\"\nionice -p $$";

/// What:
/// `fn make_world(...)` declares a helper that builds the two PATH directories:
/// one holding the `rg` shadow link and one holding the fake real `rg`.
/// It returns the temporary directory (kept alive by the caller so it is not deleted early)
/// and the PATH text.
/// Why:
/// Every test starts from the same arrangement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): { root: string; pathVariable: string } { ... }
/// ```
fn make_world() -> (tempfile::TempDir, String) {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory = root.path().join("shadow");
    let real_directory = root.path().join("real");
    fs::create_dir(&shadow_directory).expect("make the shadow directory");
    fs::create_dir(&real_directory).expect("make the real directory");
    // Shadow links and fake real tools for the three tools the tests drive; grep and find print which tool answered.
    for name in ["rg", "grep", "find"] {
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    write_script(&real_directory, "rg", REAL_RG_BODY);
    write_script(&real_directory, "grep", "printf 'REAL grep %s\\n' \"$*\"");
    write_script(&real_directory, "find", "printf 'REAL find %s\\n' \"$*\"");
    let path_variable = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// What:
/// `fn run_rg(...) -> Output` declares a helper that runs the shadow link
/// with the given arguments,
/// working directory,
/// PATH and extra environment,
/// with standard input attached to nothing.
/// Why:
/// Standard input must not be a pipe,
/// or the policy would take the run for a piped search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRg(root, args, cwd, pathVariable, env): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_rg(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    return run_tool(
        root,
        "rg",
        arguments,
        working_directory,
        path_variable,
        extra_env,
    );
}

/// What:
/// `fn run_tool(...) -> Output` declares the general helper:
/// it runs the shadow link with the given tool name.
/// Why:
/// The `grep` and `find` tests use the same arrangement as `rg` under a different name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTool(root, name, args, cwd, pathVariable, env): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_tool(
    root: &Path,
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(root.join("shadow").join(name));
    command.args(arguments);
    command.current_dir(working_directory);
    command.env_clear();
    command.env("PATH", path_variable);
    for (key, value) in extra_env {
        command.env(key, value);
    }
    command.stdin(Stdio::null());
    return command.output().expect("run the shadow");
}

/// What:
/// `fn texts(items: &[&str]) -> Vec<OsString>` declares a helper turning borrowed text slices into owned
/// operating-system texts.
/// Why:
/// `run_rg` takes arguments in the shape the process API wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]) => items;
/// ```
fn texts(items: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// What:
/// `fn run_rg_with_piped_stdin(...) -> Output` declares a helper that runs the `rg` shadow link with standard input
/// attached to a pipe.
/// Why:
/// The lost-input rule turns on a pipe exactly,
/// so the end-to-end case needs a real one.
/// `Command::output` closes the write end at once,
/// so the child sees a pipe at its end without any writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRgWithPipedStdin(root, args, cwd, pathVariable): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_rg_with_piped_stdin(
    root: &Path,
    arguments: &[OsString],
    working_directory: &Path,
    path_variable: &str,
) -> Output {
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(working_directory);
    command.env_clear();
    command.env("PATH", path_variable);
    command.stdin(Stdio::piped());
    return command.output().expect("run the shadow");
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the real tool with the arguments and at the lowest best-effort priority', () => { ... });
/// ```
#[test]
fn runs_the_real_tool_with_the_arguments_at_the_lowest_best_effort_priority() {
    let (root, path_variable) = make_world();
    let output = run_rg(
        root.path(),
        &texts(&["foo", "bar"]),
        root.path(),
        &path_variable,
        &[],
    );
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();

    // `assert!(condition, "message")` stops the test with the message when the condition is false (a macro).
    assert!(
        output.status.success(),
        "the shadow failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("REAL foo bar"),
        "arguments did not arrive: {stdout}"
    );
    // Only assert the class where `ionice` exists, since the shim runs the tool at normal priority without it.
    if Path::new("/usr/bin/ionice").exists() {
        let expected = format!("best-effort: prio {LOWEST_BEST_EFFORT_LEVEL}");
        assert!(
            stdout.contains(&expected),
            "the tool did not run at {expected}: {stdout}"
        );
    }
}

/// Positive control for the test above:
/// the same script run directly does not report level 7.
#[test]
fn the_fake_tool_alone_does_not_run_at_level_seven() {
    if !Path::new("/usr/bin/ionice").exists() {
        return;
    }
    let (root, _path_variable) = make_world();
    let direct = Command::new(root.path().join("real").join("rg"))
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run the script");
    let seventh = format!("prio {LOWEST_BEST_EFFORT_LEVEL}");
    assert!(!String::from_utf8_lossy(&direct.stdout).contains(&seventh));
}

/// The policy refusal:
/// a wide walk with no path at a repository root exits 2 with the reason on stderr.
#[test]
fn refuses_a_wide_walk_with_no_path_at_a_repository_root() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo"]),
        &repository,
        &path_variable,
        &[],
    );

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refused"));
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// The `-r` ban:
/// ripgrep's `-r` is `--replace`,
/// so the shadow refuses it anywhere with no repository needed.
#[test]
fn refuses_the_short_r_flag_with_an_explanation() {
    let (root, path_variable) = make_world();

    let output = run_rg(
        root.path(),
        &texts(&["-rl", "foo"]),
        root.path(),
        &path_variable,
        &[],
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr.contains("--replace"), "{stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");

    // The long form is explicit and must still run.
    let long_form = run_rg(
        root.path(),
        &texts(&["--replace", "X", "foo"]),
        root.path(),
        &path_variable,
        &[],
    );
    assert!(String::from_utf8_lossy(&long_form.stdout).contains("REAL --replace X foo"));
}

/// A named path bounds the walk,
/// so it runs.
#[test]
fn runs_a_wide_search_when_a_path_is_named() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo", ".github"]),
        &repository,
        &path_variable,
        &[],
    );

    assert!(String::from_utf8_lossy(&output.stdout).contains("REAL --hidden foo .github"));
}

/// The escape hatch lets one deliberate full walk through.
#[test]
fn the_escape_variable_lets_a_full_walk_through() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let output = run_rg(
        root.path(),
        &texts(&["--hidden", "foo"]),
        &repository,
        &path_variable,
        &[("SEARCH_SHADOW_ALLOW_WIDE", "1")],
    );

    assert!(String::from_utf8_lossy(&output.stdout).contains("REAL --hidden foo"));
}

/// With no real tool anywhere on PATH,
/// the shadow says so and exits 127.
#[test]
fn exits_127_when_the_real_tool_is_missing() {
    let (root, _path_variable) = make_world();
    let only_shadow = format!("{}", root.path().join("shadow").display());

    let output = run_rg(
        root.path(),
        &texts(&["foo"]),
        root.path(),
        &only_shadow,
        &[],
    );

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no real `rg`"));
}

/// An argument that is not valid UTF-8 must reach the real tool byte for byte.
#[test]
fn passes_a_non_utf8_argument_through_unchanged() {
    let (root, path_variable) = make_world();
    // A script that prints the bytes of its first argument as hex.
    write_script(
        &root.path().join("real"),
        "rg",
        "printf '%s' \"$1\" | od -An -tx1",
    );
    let arguments: Vec<OsString> = vec![OsString::from_vec(vec![0xff, 0x61])];

    let output = run_rg(root.path(), &arguments, root.path(), &path_variable, &[]);

    assert!(String::from_utf8_lossy(&output.stdout).contains("ff 61"));
}

/// `search-shadow link DIRECTORY` links only the tools that exist on PATH and reports the rest,
/// and `--help` describes the command.
#[test]
fn the_link_subcommand_links_only_present_tools_and_help_mentions_it() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let links_directory = root.path().join("bin");
    let (world, _path_variable) = make_world();
    // PATH holds the fake real tools of the world (rg, grep, find) and nothing else.
    let real_directory = world.path().join("real");
    let only_fakes = real_directory.to_string_lossy().to_string();

    let linked = Command::new(SHADOW_EXECUTABLE)
        .arg("link")
        .arg(&links_directory)
        .env_clear()
        .env("PATH", &only_fakes)
        .output()
        .expect("run link");
    let stdout = String::from_utf8_lossy(&linked.stdout).to_string();

    assert!(
        linked.status.success(),
        "{}",
        String::from_utf8_lossy(&linked.stderr)
    );
    // A tool without a real binary gets no link, so `command -v` stays honest. Both sets come from
    // the source list and the fake world's real tools, so every shadowed name gets one assertion.
    for name in SHADOWED_NAMES {
        let link = links_directory.join(name);
        if real_directory.join(name).exists() {
            assert!(
                link.symlink_metadata().is_ok(),
                "{name} link missing although the fake world has its real tool"
            );
        } else {
            assert!(
                link.symlink_metadata().is_err(),
                "{name} must not be linked when no real tool is on PATH"
            );
        }
    }
    assert!(stdout.contains("linked"), "{stdout}");
    assert!(stdout.contains("skipped, no real tool on PATH"), "{stdout}");

    let help = Command::new(SHADOW_EXECUTABLE)
        .arg("--help")
        .output()
        .expect("run help");
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("link"));
}

/// A recursive grep from a repository root is refused through the real process,
/// and a named subdirectory runs.
#[test]
fn refuses_a_recursive_grep_from_a_repository_root_but_runs_a_bounded_one() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");
    fs::create_dir_all(repository.join("package")).expect("make a subdirectory");

    let refused = run_tool(
        root.path(),
        "grep",
        &texts(&["-rn", "foo"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let allowed = run_tool(
        root.path(),
        "grep",
        &texts(&["-rn", "foo", "package"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );

    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("a whole repository"));
    assert!(refused.stdout.is_empty(), "the real tool must not have run");
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("REAL grep -rn foo package"));
}

/// The incident:
/// a shell pipeline into a search that names a path.
/// ripgrep never reads the pipe there,
/// so the shadow refuses through the real process and the pipe's lines are not silently dropped.
#[test]
fn refuses_a_shell_pipeline_into_a_search_that_names_a_path() {
    let (root, path_variable) = make_world();
    let shadow = root.path().join("shadow").join("rg");
    // The pipeline shape of 2026-11-01 (`find ... | rg --invert-match X .`), reduced to its decision. The shadow's path
    // arrives as a positional (`$1`) and is quoted where it is used, so a directory with a space or a metacharacter
    // cannot change the command.
    let script = "printf 'a\\nb\\n' | \"$1\" --invert-match X .";

    let output = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("pipeline")
        .arg(&shadow)
        .current_dir(root.path())
        .env_clear()
        .env("PATH", &path_variable)
        .output()
        .expect("run the pipeline");

    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("refused"), "{stderr}");
    assert!(stderr.contains("standard input is a pipe"), "{stderr}");
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// The same pipe with no search path runs:
/// there the pipe is the input.
#[test]
fn runs_a_piped_search_that_names_no_path() {
    let (root, path_variable) = make_world();

    let output = run_rg_with_piped_stdin(root.path(), &texts(&["X"]), root.path(), &path_variable);

    assert!(
        output.status.success(),
        "the shadow failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("REAL X"),
        "the real tool did not run"
    );
}

/// An unbounded find from a repository root is refused,
/// and the same find with a small depth limit runs.
#[test]
fn refuses_an_unbounded_find_from_a_repository_root_but_runs_a_bounded_one() {
    let (root, path_variable) = make_world();
    let repository = root.path().join("repository");
    fs::create_dir_all(repository.join(".git")).expect("make a repository root");

    let refused = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let allowed = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-maxdepth", "2", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent")],
    );
    let escaped = run_tool(
        root.path(),
        "find",
        &texts(&[".", "-name", "x"]),
        &repository,
        &path_variable,
        &[("HOME", "/nonexistent"), ("SEARCH_SHADOW_ALLOW_WIDE", "1")],
    );

    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("-maxdepth 3"));
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("REAL find . -maxdepth 2 -name x"));
    assert!(String::from_utf8_lossy(&escaped.stdout).contains("REAL find . -name x"));
}

/// What:
/// `fn make_own_home(root: &Path) -> (PathBuf, PathBuf)` makes the two folders a fixture runs in:
/// its own `HOME` and its own `XDG_RUNTIME_DIR`.
/// Why:
/// A start is probed in a world of its own,
/// and a run must not read the person's own home or write their runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeOwnHome(root: string): [string, string] {
///   const home = path.join(root, 'home');
///   const runtime = path.join(root, 'run');
///   fs.mkdirSync(home); fs.mkdirSync(runtime, { mode: 0o700 });
///   return [home, runtime];
/// }
/// ```
fn make_own_home(root: &Path) -> (PathBuf, PathBuf) {
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("run");
    fs::create_dir(&home).expect("make the fixture's home");
    fs::create_dir(&runtime).expect("make the fixture's runtime directory");
    return (home, runtime);
}

/// What:
/// `fn run_in_its_own_world(...) -> Output` runs the `rg` shadow link with the fixture's own `HOME`,
/// `XDG_RUNTIME_DIR` and `PATH`,
/// and with every other variable dropped.
/// Why:
/// `env_clear` is what keeps this machine's session bus address out of the run,
/// and the two directories are what a start may read and write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInItsOwnWorld(root, args, pathVariable, home, runtime): SpawnSyncReturns<Buffer> { ... }
/// ```
fn run_in_its_own_world(
    root: &Path,
    arguments: &[OsString],
    path_variable: &str,
    home: &Path,
    runtime: &Path,
) -> Output {
    let mut command = Command::new(root.join("shadow").join("rg"));
    command.args(arguments);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.stdin(Stdio::null());
    return command.output().expect("run the shadow");
}

/// The incident of issue 6773:
/// a file the kernel refuses (the ELF magic followed by bytes no ELF header defines) must end with the
/// shadow's own line and status 126,
/// and no shell may take the start over and report a program nobody typed.
#[test]
fn a_program_the_kernel_refuses_ends_with_the_shadow_line_and_126() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    // The first four bytes are the ELF magic; the rest is bytes no ELF header defines.
    let mut corrupt: Vec<u8> = Vec::from(*b"\x7fELF");
    corrupt.resize(512, 0x41);
    crate::through_a_child_process::write_program(&root.path().join("real").join("rg"), &corrupt);

    // The exec path: a search, so the shadow is replaced by the program.
    let exec_mode = run_in_its_own_world(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(
        exec_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool a person typed and the program the lookup chose: {line}"
    );
    assert!(
        line.contains(&root.path().join("real").join("rg").display().to_string()),
        "the line must name the program the lookup chose: {line}"
    );
    assert!(line.contains("Exec format error (os error 8)"), "{line}");
    assert!(
        line.contains("kernel"),
        "the line must say the kernel refused the file: {line}"
    );
    assert!(
        !line.contains("/bin/sh"),
        "a shell took the start over: {line}"
    );
    assert!(
        exec_mode.stdout.is_empty(),
        "the program must not have run: {}",
        String::from_utf8_lossy(&exec_mode.stdout)
    );

    // The spawn path of the same crate starts the same file, and must print the same line for the same fault.
    let spawn_mode = run_in_its_own_world(
        root.path(),
        &texts(&["--version"]),
        &path_variable,
        &home,
        &runtime,
    );
    assert_eq!(spawn_mode.status.code(), Some(EXEC_FAILED_EXIT_CODE));
    assert_eq!(
        String::from_utf8_lossy(&spawn_mode.stderr),
        line,
        "the exec path and the spawn path must print one line for one fault"
    );
}

/// The incident of issue 6781:
/// a script whose interpreter does not exist is still there,
/// and the line must say so,
/// because the system's own words blame the file a person can see.
#[test]
fn a_program_whose_interpreter_is_missing_says_the_file_is_still_there() {
    let (root, path_variable) = make_world();
    let (home, runtime) = make_own_home(root.path());
    crate::through_a_child_process::write_program(
        &root.path().join("real").join("rg"),
        b"#!/nonexistent/interpreter\nprintf 'unreachable\\n'\n",
    );

    let exec_mode = run_in_its_own_world(
        root.path(),
        &texts(&["needle"]),
        &path_variable,
        &home,
        &runtime,
    );
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(exec_mode.status.code(), Some(EXEC_FAILED_EXIT_CODE), "{line}");
    assert!(
        line.starts_with("search-shadow: could not start `rg` at "),
        "the line must name the tool a person typed and the program the lookup chose: {line}"
    );
    assert!(
        line.contains("is there"),
        "the program exists, so the line must not blame it: {line}"
    );
    assert!(
        line.contains("/nonexistent/interpreter"),
        "the line must name the interpreter that is missing: {line}"
    );
    assert!(
        !line.contains("/bin/sh"),
        "a shell took the start over: {line}"
    );

    let spawn_mode = run_in_its_own_world(
        root.path(),
        &texts(&["--version"]),
        &path_variable,
        &home,
        &runtime,
    );
    assert_eq!(spawn_mode.status.code(), Some(EXEC_FAILED_EXIT_CODE));
    assert_eq!(
        String::from_utf8_lossy(&spawn_mode.stderr),
        line,
        "the exec path and the spawn path must print one line for one fault"
    );
}
