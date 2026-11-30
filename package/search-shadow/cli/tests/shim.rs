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

/// What:
/// `use std::ffi::OsStr;` imports the borrowed operating-system text, which names a directory whose bytes need not be
/// valid UTF-8, and `use std::os::unix::ffi::OsStrExt;` imports the trait that adds `OsStr::from_bytes`,
/// which builds one from a list of raw bytes.
/// Why:
/// One test passes a directory name whose last byte is `0xFF`, which no string literal can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xff]);
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// Imports the borrowed path type and its owned sibling.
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

/// What:
/// `fn link_world() -> (tempfile::TempDir, String)` makes a world for the `link` command's tests:
/// `home` and `run` (the directory that `XDG_RUNTIME_DIR` names) for the child process's own environment,
/// and `tools`, which holds one stand-in `rg` script.
/// It answers the guard that keeps the world alive and the `tools` path as text for `PATH`.
/// Why:
/// `link` links a name only when a real program of that name is on PATH,
/// so a world whose PATH holds one stand-in gives exactly one link and nothing left to this machine's tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkWorld(): [TempDir, string] { ... }
/// ```
fn link_world() -> (tempfile::TempDir, String) {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    fs::create_dir(root.path().join("home")).expect("make the fixture home");
    fs::create_dir(root.path().join("run")).expect("make the fixture runtime directory");
    let tools = root.path().join("tools");
    fs::create_dir(&tools).expect("make the fixture tools directory");
    // The stand-in says nothing about real ripgrep: it exists so the PATH lookup finds a program named `rg`.
    write_script(&tools, "rg", "exit 0");
    return (root, tools.to_string_lossy().to_string());
}

/// What:
/// `fn run_link(root: &Path, links_directory: &OsStr, path_variable: &str) -> Output` starts the built binary as
/// `search-shadow link LINKS_DIRECTORY` with its own HOME, XDG_RUNTIME_DIR and PATH, and answers what it wrote and
/// the status it ended with.
/// Why:
/// The directory travels as the bytes the shell passed, and only a real start shows whether the program still holds
/// those bytes when it reaches the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLink(root, linksDirectory: Buffer, pathVariable: string) { ... }
/// ```
fn run_link(
    root: &Path,
    links_directory: &OsStr,
    path_variable: &str,
) -> Output {
    let mut command = Command::new(SHADOW_EXECUTABLE);
    command.arg("link");
    command.arg(links_directory);
    command.current_dir(root);
    command.env_clear();
    command.env("HOME", root.join("home"));
    command.env("XDG_RUNTIME_DIR", root.join("run"));
    command.env("PATH", path_variable);
    return command.output().expect("run link");
}

/// What:
/// `fn entry_names(directory: &Path) -> Vec<OsString>` lists the names in a directory as the operating system spells
/// them.
/// `Vec<OsString>` is an owned growable list of operating-system text; the sibling `Vec<String>` could not hold a name
/// with a byte that is not valid UTF-8.
/// Why:
/// What appeared on disk is the whole question of these two tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryNames(directory: string): Buffer[] { return fs.readdirSync(directory); }
/// ```
fn entry_names(directory: &Path) -> Vec<OsString> {
    let entries = fs::read_dir(directory).expect("list the directory");
    let mut names: Vec<OsString> = Vec::new();
    for entry in entries {
        let directory_entry = entry.expect("read one directory entry");
        names.push(directory_entry.file_name());
    }
    return names;
}

/// What:
/// `fn says(output: &Output, text: &str) -> bool` answers whether the given text appears in the child's standard
/// error.
/// Why:
/// A refusal is a line a person reads, so a test checks the line and not only the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function says(output, text) { return output.stderr.toString('utf8').includes(text); }
/// ```
fn says(
    output: &Output,
    text: &str,
) -> bool {
    // `.stderr` holds bytes; `from_utf8_lossy` turns them into text for this comparison alone.
    return String::from_utf8_lossy(&output.stderr).contains(text);
}

/// What:
/// `fn built_binary_real_path() -> PathBuf` answers the path of the binary these tests start, with every symbolic link
/// on the way resolved.
/// Why:
/// Each link the program makes points at its own executable, and the test compares that target with the program it
/// started without depending on how cargo spells the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtBinaryRealPath(): string { return fs.realpathSync(SHADOW_EXECUTABLE); }
/// ```
fn built_binary_real_path() -> PathBuf {
    return fs::canonicalize(SHADOW_EXECUTABLE).expect("resolve the built binary's path");
}

/// A directory argument whose last byte is `0xFF` is used as those bytes or refused with a line that names them,
/// and the program never makes a directory out of a text form in which the byte was replaced.
/// On this development machine's file system (ZFS answers `EILSEQ` for a name that is not valid UTF-8) the run is the
/// refusal; a file system that holds such a name takes the other branch.
#[test]
fn the_link_subcommand_never_uses_a_directory_the_argument_does_not_name() {
    let (root, path_variable) = link_world();

    // What:     `OsStr::from_bytes(b"linkdir\xff")` builds the directory's name from its bytes, and
    // `root.path().join(...)` puts that name under the world.
    // Why:      The byte `0xFF` is not valid UTF-8, so the name can only reach the program as bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argument = path.join(root.path(), Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xff]));
    // ```
    let argument: PathBuf = root.path().join(OsStr::from_bytes(b"linkdir\xff"));

    // What:     `fs::create_dir(&argument).err()` answers `Some(error)` when the file system will not hold this name
    // and `None` when it makes the directory.
    // Why:      Which of the two correct answers the program owes is the file system's to say, so the test asks it
    // once, before the run, and then holds the program to the matching answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refusal; try { fs.mkdirSync(argument); } catch (error) { refusal = error; }
    // ```
    let refusal = fs::create_dir(&argument).err();
    // A file system that made the directory holds the name; it is removed again so the program, not this test, makes
    // the directory the run below uses.
    if refusal.is_none() {
        fs::remove_dir(&argument).expect("remove the probe directory");
    }

    let output = run_link(root.path(), argument.as_os_str(), &path_variable);

    // What:     `OsStr::from_bytes(b"linkdir\xef\xbf\xbd")` is the same name with the byte `0xFF` replaced by the
    // replacement character `U+FFFD`, whose UTF-8 form is those three bytes.
    // Why:      That is the name a text conversion invents, and it must never appear: a person who typed one byte must
    // not receive a folder named after three others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invented = Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xef, 0xbf, 0xbd]);
    // ```
    let invented_name: OsString = OsString::from(OsStr::from_bytes(b"linkdir\xef\xbf\xbd"));
    assert!(
        !entry_names(root.path()).contains(&invented_name),
        "no directory named with the replacement character appears"
    );

    if refusal.is_some() {
        assert_eq!(
            output.status.code(),
            Some(1),
            "a directory the file system refuses ends the run with status 1"
        );
        // The line names the argument's own bytes: `Path`'s debug form writes the byte `0xFF` as `\xFF` inside quotes.
        assert!(
            says(&output, "linkdir\\xFF"),
            "the line names the argument's byte: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            argument.symlink_metadata().is_err(),
            "no directory is left where the file system refused the name"
        );
    } else {
        assert_eq!(
            output.status.code(),
            Some(0),
            "a directory the file system holds is linked into: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_link(argument.join("rg")).expect("read the link the run made"),
            built_binary_real_path()
        );
    }
}

/// An ordinary directory of valid text is linked into as before,
/// so the bytes the command line now carries have not cost the everyday case anything.
#[test]
fn the_link_subcommand_links_a_real_tool_into_an_ordinary_directory() {
    let (root, path_variable) = link_world();
    let links_directory = root.path().join("bin");

    let output = run_link(root.path(), links_directory.as_os_str(), &path_variable);

    assert_eq!(
        output.status.code(),
        Some(0),
        "the run succeeds: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link the run made"),
        built_binary_real_path()
    );
    // The program says what it linked and where the link points; `format!` builds the expected line from the same two
    // values the program reads.
    let written = String::from_utf8_lossy(&output.stdout);
    assert!(
        written.contains(&format!(
            "linked {} -> {}",
            links_directory.join("rg").display(),
            built_binary_real_path().display()
        )),
        "the line names the link and its target: {written}"
    );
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
