//! What:
//! The controls of issue 6753:
//! a `pnpm` that is a script whose first line names an interpreter that is not there
//! is started by the shadow like any other program,
//! the kernel answers `ENOENT` for it,
//! and the line a person reads has to say that the file exists
//! and that the interpreter its first line names is what is missing.
//! Why:
//! `execve` answers `ENOENT` both for a file that is not there and for a file whose
//! interpreter or loader is not there,
//! so the system's own sentence (`No such file or directory`) told a person that a file
//! standing in front of them did not exist,
//! and named no repair.
//! Every test here starts the built binary,
//! so it holds the line a person sees,
//! not a function that builds it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-line-when-the-interpreter-is-missing.ts
//! test('a script whose interpreter is missing is named as a file that exists', () => { ... });
//! test('a program whose loader is missing is named as a file that exists', () => { ... });
//! test('a working pnpm behind neither prints nothing of the sentence', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// What:
/// `use std::fs;` imports the file-system module,
/// which writes the fixture scripts and reads the program this test patches.
/// Why:
/// Every case here is a file of a particular kind,
/// so the tests make those files themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::os::unix::fs::{PermissionsExt, symlink};` imports two helpers:
/// `PermissionsExt` adds `from_mode` to a set of permissions,
/// so a mode such as `0o755` can be built,
/// and `symlink` makes the link named `pnpm` that starts the shadow.
/// Why:
/// A script only starts when its execute bits are set,
/// and the shadow only acts as `pnpm` when it is started under that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// // chmodSync(path, 0o755) is the permissions part.
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path type and the owned one:
/// the borrowed one's sibling `&str` is text that cannot carry a path's bytes,
/// and the owned one's sibling is `String`.
/// Why:
/// The builders lend a folder and answer a path the tests keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: Node uses one string type for both.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use std::process::{Command, Output};` imports the builder that starts the shadow
/// and the captured answer every control reads.
/// Why:
/// The subject of every test is what a person sees when the start fails,
/// and that is the child's captured standard error and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync, SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `use pnpm_shadow::constants::EXEC_FAILED_EXIT_CODE;` imports the code the shadow exits with
/// when it found a program and could not start it (the shell's 126).
/// Why:
/// The expectations derive the number from the crate,
/// so a change to the constant cannot leave a test asserting a number nobody uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE } from 'pnpm_shadow/constants';
/// ```
use pnpm_shadow::constants::EXEC_FAILED_EXIT_CODE;

/// The built `pnpm-shadow` binary,
/// which Cargo builds before it runs these tests.
const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// Where these tests' scratch goes:
/// the package's build directory,
/// never the system temporary directory.
const SCRATCH_ROOT: &str = env!("CARGO_TARGET_TMPDIR");

/// The name the shadow answers to,
/// which is also the name of every program these tests put on `PATH`.
const TOOL: &str = "pnpm";

/// What the stand-in for the real `pnpm` prints first,
/// so a test can tell its output from the shadow's.
const STAND_IN_MARKER: &str = "stand-in-pnpm-ran";

/// The code the stand-in exits with:
/// a number no default maps to,
/// so a pass-through is visible.
const STAND_IN_EXIT_CODE: i32 = 9;

/// The interpreter the fixture script's first line names,
/// which no machine answers on:
/// this is the state issue 6753 is about.
const MISSING_INTERPRETER: &str = "/nonexistent/interpreter";

/// The arguments of a run that the shadow passes straight to the real tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASS_THROUGH_ARGUMENTS = ['run', 'task'];
/// ```
const PASS_THROUGH_ARGUMENTS: &[&str] = &["run", "task"];

/// The argument of a run that keeps the shadow alive to print the notice,
/// so the start of the real tool is a child rather than a replacement.
const VERSION_ARGUMENT: &str = "--version";

/// What:
/// `const START_ARGUMENTS: [&[&str]; 2]` holds the argument lists that reach the shadow's two print sites:
/// a pass-through run replaces the shadow with the tool,
/// and a version request starts it as a child.
/// Why:
/// Both sites build the new sentence,
/// and a control over one of them alone would pass with the other left blaming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_ARGUMENTS = [['run', 'task'], ['--version']];
/// ```
const START_ARGUMENTS: [&[&str]; 2] = [PASS_THROUGH_ARGUMENTS, &[VERSION_ARGUMENT]];

/// What:
/// `const LOADER_PATH: &[u8]` is the loader path this machine's `/bin/true` is built to need,
/// written as bytes with the closing zero the binary keeps it with.
/// Why:
/// The second case of issue 6753 is a compiled program whose loader is not there,
/// and patching that path inside a copy is how the test reaches it without root.
/// The bytes are a copy of what `file /bin/true` prints for this machine,
/// and the test fails loudly when a machine's `/bin/true` names another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_PATH = Buffer.from('/lib64/ld-linux-x86-64.so.2\0', 'latin1');
/// ```
const LOADER_PATH: &[u8] = b"/lib64/ld-linux-x86-64.so.2\x00";

/// What:
/// `const LOADER_PATH_THAT_IS_NOT_THERE: &[u8]` is the same path with its last digit changed,
/// so it is the same length and nothing on the machine answers on it.
/// Why:
/// The kernel reads the loader path out of the binary by offset,
/// so a patch of another length would corrupt the file rather than reach the case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_PATH_THAT_IS_NOT_THERE = Buffer.from('/lib64/ld-linux-x86-64.so.3\0', 'latin1');
/// ```
const LOADER_PATH_THAT_IS_NOT_THERE: &[u8] = b"/lib64/ld-linux-x86-64.so.3\x00";

/// What:
/// `struct World` is one test's world:
/// the scratch guard that removes the folder when the test ends,
/// the folders the entries are made in,
/// the `HOME` and `XDG_RUNTIME_DIR` the shadow is given,
/// the folder the shadow is started in,
/// and the link named `pnpm` that starts it.
/// Why:
/// The shadow must write nothing outside the scratch folder (issue 6873),
/// and every test builds the same world the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { guard: TempDir; root: string; home: string; runtime: string; work: string; shadowFolder: string; link: string };
/// ```
struct World {
    // What:     `_guard` holds the scratch directory alive for as long as the world lives; the leading underscore
    //           says nothing reads it, and dropping it is what removes the folder.
    // Why:      A `TempDir` removes its folder when it is dropped, so a world that dropped it at once would leave the
    //           tests pointing at nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guard: TempDir;
    // ```
    _guard: tempfile::TempDir,
    /// The folder every entry of a test is made in.
    root: PathBuf,
    /// The `HOME` the shadow is given.
    home: PathBuf,
    /// The `XDG_RUNTIME_DIR` the shadow is given,
    /// which is where its notice handshake and start names go.
    runtime: PathBuf,
    /// The folder the shadow is started in.
    work: PathBuf,
    /// The folder holding the link named `pnpm` that starts the shadow.
    shadow_folder: PathBuf,
}

/// What:
/// `fn make_world() -> World` makes the scratch folder,
/// its `home`,
/// `run`,
/// `work` and `shadow` folders,
/// and the link named `pnpm` to the built shadow.
/// Why:
/// Every test starts from this arrangement,
/// so what a test says is only the program it puts on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): World { /* mkdtemp under the build folder, mkdir the five, symlink the shadow */ }
/// ```
fn make_world() -> World {
    fs::create_dir_all(SCRATCH_ROOT).expect("make the scratch root");
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(SCRATCH_ROOT).expect("make a scratch directory");
    let root: PathBuf = guard.path().to_path_buf();
    let home: PathBuf = a_folder_holding("home", &root);
    let runtime: PathBuf = a_folder_holding("run", &root);
    let work: PathBuf = a_folder_holding("work", &root);
    let shadow_folder: PathBuf = a_folder_holding("shadow", &root);
    link_the_shadow(&shadow_folder);
    // What:     The struct literal names every folder the world holds, one field per line.
    // Why:      A test reads a folder by name, so the five are built here and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { _guard: guard, root, home, runtime, work, shadowFolder };
    // ```
    return World {
        _guard: guard,
        root,
        home,
        runtime,
        work,
        shadow_folder,
    };
}

/// What:
/// `fn a_folder_holding(kind_name: &str, root: &Path) -> PathBuf` makes one folder inside `root`
/// and answers its path.
/// Why:
/// A `PATH` is a list of folders,
/// and every test builds its list from folders made this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderHolding(kindName: string, root: string): string { const folder = join(root, kindName); mkdirSync(folder, { recursive: true }); return folder; }
/// ```
fn a_folder_holding(
    kind_name: &str,
    root: &Path,
) -> PathBuf {
    let folder: PathBuf = root.join(kind_name);
    fs::create_dir_all(&folder).expect("make a folder");
    // What:     `folder` is the path this call answers; it is moved out here because nothing else reads it.
    // Why:      The caller needs the path to put on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder;
    // ```
    return folder;
}

/// What:
/// `fn link_the_shadow(folder: &Path) -> PathBuf` puts a symbolic link named `pnpm` to the built shadow in `folder`
/// and answers the link's path.
/// Why:
/// The shadow answers to the name it was started as,
/// so this link is how a test starts it in shadow mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linkTheShadow = (folder: string): string => { const link = join(folder, TOOL); symlinkSync(SHADOW_BINARY, link); return link; };
/// ```
fn link_the_shadow(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let link: PathBuf = folder.join(TOOL);
    symlink(SHADOW_BINARY, &link).expect("link the shadow as pnpm");
    // What:     The link's own path, which is the program `PATH` names.
    // Why:      `run` starts the shadow through the world's folder, and this is the file that stands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return link;
    // ```
    return link;
}

/// What:
/// `fn a_script_whose_interpreter_is_missing(folder: &Path) -> PathBuf` writes a script named `pnpm` in `folder`
/// whose first line names [`MISSING_INTERPRETER`],
/// leaves its execute bits set,
/// and answers its path.
/// Why:
/// This is the fixture of issue 6753:
/// a file that exists and is executable,
/// and a start that answers `ENOENT` anyway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aScriptWhoseInterpreterIsMissing = (folder: string): string => { const file = join(folder, TOOL); writeFileSync(file, `#!${MISSING_INTERPRETER}\necho ${STAND_IN_MARKER} "$@"\n`); chmodSync(file, 0o755); return file; };
/// ```
fn a_script_whose_interpreter_is_missing(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    let script: String = format!("#!{MISSING_INTERPRETER}\necho {STAND_IN_MARKER} \"$@\"\n");
    fs::write(&candidate, script).expect("write the script");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(0o755)).expect("make it executable");
    // What:     The script's own path, which is what the shadow chooses from `PATH` and names in its line.
    // Why:      The test asserts about a line that names this path, so it needs the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidate;
    // ```
    return candidate;
}

/// What:
/// `fn a_program_whose_loader_is_missing(folder: &Path) -> PathBuf` copies this machine's `/bin/true` into `folder`
/// under the name `pnpm`,
/// replaces the loader path inside the copy with one nothing answers on,
/// and answers the copy's path.
/// Why:
/// `execve` answers `ENOENT` for a compiled program whose loader is not there as well,
/// which is the second half of what issue 6753 asks the line to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramWhoseLoaderIsMissing = (folder: string): string => { const bytes = readFileSync('/bin/true'); /* replace LOADER_PATH with LOADER_PATH_THAT_IS_NOT_THERE */ writeFileSync(join(folder, TOOL), bytes); chmodSync(..., 0o755); return candidate; };
/// ```
fn a_program_whose_loader_is_missing(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    // What:     `let mut bytes: Vec<u8>` is a growable list of bytes that this function writes into later; `mut`
    //           says the binding may be changed after it is made, and `Vec<u8>` is the owned list (its borrowed
    //           sibling is `&[u8]`).
    // Why:      The loader path inside the copy is overwritten in place, which needs a value this function may change.
    //           `Vec<u8>` and not `&[u8]` because the bytes are this copy's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes: Buffer = readFileSync('/bin/true');
    // ```
    let mut bytes: Vec<u8> =
        fs::read("/bin/true").expect("read a compiled program of this machine");
    // What:     `let mut found_at: Option<usize> = None` starts the answer as the absent case of `Option`, which is
    //           "the loader path stands nowhere in these bytes"; `mut` says the loop below may replace it.
    // Why:      A machine whose `/bin/true` is static, or is built for another loader path, has no such bytes, and a
    //           patched copy of it would then answer something other than `ENOENT`. The test says so instead of
    //           passing for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let foundAt: number | undefined = undefined;
    // ```
    let mut found_at: Option<usize> = None;
    // What:     `let mut offset: usize = 0;` is where the search stands in the bytes, from the first one on.
    // Why:      The loader path may start anywhere in the program, so every place is tried in turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    // What:     The condition keeps the window inside the bytes: `offset + LOADER_PATH.len()` is the place just after
    //           the bytes a window at `offset` would read, and it may reach the end but not pass it.
    // Why:      A window that ran past the end would not be a comparison of the same length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (offset + LOADER_PATH.length <= bytes.length) {
    // ```
    while offset + LOADER_PATH.len() <= bytes.len() {
        // What:     `&bytes[offset..window_end]` lends that window of bytes, and the comparison asks whether it is the
        //           loader path itself; `*LOADER_PATH` is the array behind the constant, which the comparison reads.
        // Why:      This is the search itself: the first window equal to the loader path is where the patch lands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.subarray(offset, offset + LOADER_PATH.length).equals(LOADER_PATH)) { foundAt = offset; break; }
        // ```
        let window_end: usize = offset + LOADER_PATH.len();
        if bytes[offset..window_end] == *LOADER_PATH {
            found_at = Some(offset);
            break;
        }
        offset += 1;
    }
    // What:     `.expect(...)` takes the offset out of the present case of `Option`, and fails the test with that text
    //           in the absent case.
    // Why:      Every line below rests on the program holding the loader path, so a machine that differs has to say
    //           so rather than let the control pass for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start: number = expectFound(foundAt, '/bin/true is built for another loader path on this machine');
    // ```
    let start: usize = found_at.expect(
        "/bin/true is built for another loader path on this machine, so this control cannot reach its case",
    );
    let end: usize = start + LOADER_PATH_THAT_IS_NOT_THERE.len();
    // What:     `bytes[start..end].copy_from_slice(...)` overwrites that run of bytes in place with the path nothing
    //           answers on, and `.len()` being equal from the two constants is what makes the ranges line up.
    // Why:      The copy has to stay a valid program of the same shape, and only the loader path inside it changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(LOADER_PATH_THAT_IS_NOT_THERE, start);
    // ```
    bytes[start..end].copy_from_slice(LOADER_PATH_THAT_IS_NOT_THERE);
    fs::write(&candidate, bytes).expect("write the patched copy");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(0o755)).expect("make it executable");
    // What:     The copy's own path, which is the program the shadow chooses and names.
    // Why:      The test asserts about a line that names this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidate;
    // ```
    return candidate;
}

/// What:
/// `fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf` writes a shell script named `pnpm` in `folder`
/// that prints [`STAND_IN_MARKER`] with the arguments it was given and exits with [`STAND_IN_EXIT_CODE`].
/// Why:
/// This is a stand-in written here,
/// not a capture of any pnpm:
/// it exists to show that a `PATH` holding no broken program still starts the tool and prints nothing of this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aStandIn = (folder: string): string => { const file = join(folder, TOOL); writeFileSync(file, `#!/bin/sh\nprintf '${STAND_IN_MARKER} %s\\n' "$*"\nexit ${STAND_IN_EXIT_CODE}\n`); chmodSync(file, 0o755); return file; };
/// ```
fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    let script: String =
        format!("#!/bin/sh\nprintf '{STAND_IN_MARKER} %s\\n' \"$*\"\nexit {STAND_IN_EXIT_CODE}\n");
    fs::write(&candidate, script).expect("write the stand-in");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(0o755)).expect("make it executable");
    // What:     The stand-in's own path.
    // Why:      A test that asserts about the stand-in's output still needs to know it was the program chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidate;
    // ```
    return candidate;
}

/// What:
/// `fn run(world: &World, entries: &[PathBuf], arguments: &[&str]) -> Output` starts the shadow through the world's
/// link with a `PATH` of `entries`,
/// the world's `HOME` and `XDG_RUNTIME_DIR`,
/// and captures the three answers.
/// Why:
/// The environment is emptied because a variable this test process inherited could steer the shadow,
/// and both directories are the world's own so no start writes outside the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = (world: World, entries: string[], args: string[]): Output => spawnSync(join(world.shadowFolder, TOOL), args, { cwd: world.work, env: { PATH: entries.join(':'), HOME: world.home, XDG_RUNTIME_DIR: world.runtime } });
/// ```
fn run(
    world: &World,
    entries: &[PathBuf],
    arguments: &[&str],
) -> Output {
    let mut texts: Vec<String> = Vec::new();
    for entry in entries {
        texts.push(entry.display().to_string());
    }
    let path_variable: String = texts.join(":");
    let mut command: Command = Command::new(world.shadow_folder.join(TOOL));
    command.args(arguments);
    command.current_dir(&world.work);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    // What:     `.output()` starts the shadow and waits for it, capturing standard output, standard error and the
    //           status.
    // Why:      Every control reads the line off standard error and the code off the status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.output();
    // ```
    return command.output().expect("start the shadow");
}

/// What:
/// `fn stderr_of(output: &Output) -> String` answers the standard error of one run as text.
/// Why:
/// Every control below reads the line a person reads,
/// and that line is on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderrOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
fn stderr_of(output: &Output) -> String {
    // What:     `String::from_utf8_lossy(&output.stderr)` reads the captured bytes as text, replacing any byte that
    //           is not valid text with a marker instead of refusing the value.
    // Why:      The line is this crate's own and is text; the lossy read keeps a failure readable if it ever is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stderr.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(&output.stderr).to_string();
    return text;
}

/// What:
/// `fn the_path_of(world: &World) -> Vec<PathBuf>` is the `PATH` of a world whose only entry is the folder that
/// starts the shadow.
/// Why:
/// The shadow stands first on `PATH` on a real machine,
/// and the program under test comes behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePathOf = (world: World): string[] => [world.shadowFolder];
/// ```
fn the_path_of(world: &World) -> Vec<PathBuf> {
    // What:     `world.shadow_folder.clone()` copies the folder's path so the list owns one while the world keeps its
    //           own, and `vec![...]` builds a one-element list holding that copy.
    // Why:      The entry a test adds to it comes after the shadow, as it does on a real machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [world.shadowFolder];
    // ```
    return vec![world.shadow_folder.clone()];
}

#[test]
fn a_script_whose_interpreter_is_missing_is_named_as_a_file_that_exists() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-missing-interpreter", &world.root);
    let script: PathBuf = a_script_whose_interpreter_is_missing(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    // What:     The loop runs the two start paths the shadow prints the line from: the one that replaces the shadow
    //           with the tool, and the one that starts it as a child.
    // Why:      A control over one of them would pass with the other left blaming a file that exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arguments of START_ARGUMENTS) { ... }
    // ```
    for arguments in START_ARGUMENTS {
        let output: Output = run(&world, &path, arguments);
        let stderr: String = stderr_of(&output);

        // What:     `Some(EXEC_FAILED_EXIT_CODE)` is the code a shell answers for a program it found and could not
        //           start, which is 126 and not 127 (`no such command`).
        // Why:      The file is there, so a person must not be told the search found nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(output.status).toBe(EXEC_FAILED_EXIT_CODE);
        // ```
        assert_eq!(
            output.status.code(),
            Some(EXEC_FAILED_EXIT_CODE),
            "{stderr}"
        );
        // What:     `starts_with` reads the one shape every refused start has: the program's name after `could not
        //           start`.
        // Why:      A person reading any refused start has to meet the same beginning, whatever the cause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr.startsWith(`pnpm-shadow: could not start ${script}: `)).toBe(true);
        // ```
        assert!(
            stderr.starts_with(&format!(
                "pnpm-shadow: could not start {}: ",
                script.display()
            )),
            "the line lost its shape: {stderr}"
        );
        // What:     `contains("exists and is executable")` is the claim that the file is there, which is what the
        //           system's own sentence denied.
        // Why:      Issue 6753: the person is told a file that exists does not exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toContain('exists and is executable');
        // ```
        assert!(
            stderr.contains("exists and is executable"),
            "the line does not say the file is there: {stderr}"
        );
        // What:     `contains(MISSING_INTERPRETER)` is the first line's interpreter, named as the thing that is not
        //           there.
        // Why:      Naming it is the repair: the person either puts an interpreter that exists on that line or
        //           removes the line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toContain(MISSING_INTERPRETER);
        // ```
        assert!(
            stderr.contains(MISSING_INTERPRETER),
            "the line does not name the interpreter its first line names: {stderr}"
        );
        // What:     `!stderr.contains("No such file or directory")` is the whole defect of issue 6753: the system's
        //           sentence about a missing file, said of a file that is there.
        // Why:      Nothing in the new line may repeat it, or the person still reads that the file does not exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).not.toContain('No such file or directory');
        // ```
        assert!(
            !stderr.contains("No such file or directory"),
            "the line still blames a file that exists: {stderr}"
        );
        // What:     `contains("pnpm-shadow: what to do: name an interpreter that is there on that line")` is the second
        //           part of the message: the repair, on a line of its own (issue 6755).
        // Why:      Issue 6755: the sentence named the file and no repair in a part a reader could act on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toContain('pnpm-shadow: what to do: name an interpreter that is there on that line');
        // ```
        assert!(
            stderr.contains(
                "pnpm-shadow: what to do: name an interpreter that is there on that line"
            ),
            "the message does not say what to do about the missing interpreter: {stderr}"
        );
        // What:     The third part says what the status the caller reads means, including that pnpm never ran.
        // Why:      A person whose command stopped is given a number and nothing about it otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toContain('pnpm-shadow: exit status: ');
        // expect(stderr).toContain('nothing of pnpm ran');
        // ```
        assert!(
            stderr.contains("pnpm-shadow: exit status: "),
            "the message does not say what its exit status means: {stderr}"
        );
        assert!(
            stderr.contains("nothing of pnpm ran"),
            "the message does not say that pnpm never ran: {stderr}"
        );
    }

    // What:     `fs::write` puts a first line naming `/bin/sh` on the same script, which is the repair the second part
    //           names, and the run below is the same command again.
    // Why:      A remedy is only true when carrying it out makes the command work, and this is the run that shows it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(script, `#!/bin/sh\nprintf '${STAND_IN_MARKER} %s\\n' "$*"\nexit ${STAND_IN_EXIT_CODE}\n`);
    // ```
    let repaired: String =
        format!("#!/bin/sh\nprintf '{STAND_IN_MARKER} %s\\n' \"$*\"\nexit {STAND_IN_EXIT_CODE}\n");
    fs::write(&script, repaired).expect("name an interpreter that is there");
    let after_the_repair: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let repaired_stderr: String = stderr_of(&after_the_repair);
    // What:     The script's own line and code say the script ran under the interpreter its first line now names.
    // Why:      That is what a person following the sentence has to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterTheRepair.status).toBe(STAND_IN_EXIT_CODE);
    // expect(stdoutOf(afterTheRepair)).toContain(STAND_IN_MARKER);
    // ```
    assert_eq!(
        after_the_repair.status.code(),
        Some(STAND_IN_EXIT_CODE),
        "{repaired_stderr}"
    );
    assert!(
        String::from_utf8_lossy(&after_the_repair.stdout).contains(STAND_IN_MARKER),
        "the script did not run once its first line named an interpreter that is there: {}",
        String::from_utf8_lossy(&after_the_repair.stdout)
    );
    assert!(
        repaired_stderr.is_empty(),
        "a working start met a line meant for a refused one: {repaired_stderr}"
    );
}

#[test]
fn a_program_whose_loader_is_missing_is_named_as_a_file_that_exists() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-missing-loader", &world.root);
    let program: PathBuf = a_program_whose_loader_is_missing(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(
        stderr.starts_with(&format!(
            "pnpm-shadow: could not start {}: ",
            program.display()
        )),
        "the line lost its shape: {stderr}"
    );
    assert!(
        stderr.contains("exists and is executable"),
        "the line does not say the file is there: {stderr}"
    );
    // What:     `contains("loader")` is the half of the sentence a compiled program gets: the loader it was built to
    //           need is what is not there.
    // Why:      A script's first line is not there to be named, so the line has to say what else can be missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).toContain('loader');
    // ```
    assert!(
        stderr.contains("loader"),
        "the line does not say a loader is what is missing: {stderr}"
    );
    assert!(
        !stderr.contains("No such file or directory"),
        "the line still blames a file that exists: {stderr}"
    );
    // What:     The second part names the loader the program was built against, and the third says what the status
    //           means (issue 6755).
    // Why:      The loader arm had a cause and no repair, and a person has to be told which file to install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).toContain('pnpm-shadow: what to do: use a build of the program made for this machine');
    // expect(stderr).toContain('nothing of pnpm ran');
    // ```
    assert!(
        stderr
            .contains("pnpm-shadow: what to do: use a build of the program made for this machine"),
        "the message does not say what to do about the missing loader: {stderr}"
    );
    assert!(
        stderr.contains("pnpm-shadow: exit status: "),
        "the message does not say what its exit status means: {stderr}"
    );
    assert!(
        stderr.contains("nothing of pnpm ran"),
        "the message does not say that pnpm never ran: {stderr}"
    );

    // What:     `fs::copy` puts this machine's own `/bin/true` in the program's place, which is the build the second
    //           part names, and the run below is the same command again.
    // Why:      A remedy is only true when carrying it out makes the command work, and this is the run that shows it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync('/bin/true', program);
    // ```
    fs::copy("/bin/true", &program).expect("put a build made for this machine in place");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    let after_the_build: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let built_stderr: String = stderr_of(&after_the_build);
    // What:     `/bin/true` exits 0 and prints nothing, so a clean status and an empty standard error are the whole
    //           answer of a start that worked.
    // Why:      That is what a person following the sentence has to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterTheBuild.status).toBe(0);
    // expect(stderrOf(afterTheBuild)).toBe('');
    // ```
    assert_eq!(after_the_build.status.code(), Some(0), "{built_stderr}");
    assert!(
        built_stderr.is_empty(),
        "a working start met a line meant for a refused one: {built_stderr}"
    );
}

#[test]
fn a_working_pnpm_prints_nothing_of_this_line() {
    let world: World = make_world();
    let real_folder: PathBuf = a_folder_holding("real", &world.root);
    a_stand_in_for_the_real_tool(&real_folder);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(real_folder);

    let output: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = stderr_of(&output);

    // What:     The stand-in's own code and its own marker are what a working start answers.
    // Why:      The sentence this issue adds is for a refused start only, and a working tool must not meet it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(STAND_IN_EXIT_CODE);
    // expect(stdout).toBe(`stand-in-pnpm-ran run task\n`);
    // expect(stderr).toBe('');
    // ```
    assert_eq!(output.status.code(), Some(STAND_IN_EXIT_CODE), "{stderr}");
    assert_eq!(
        stdout,
        format!("{STAND_IN_MARKER} run task\n"),
        "the stand-in's own output did not reach the caller"
    );
    assert!(
        stderr.is_empty(),
        "a working pnpm met a line meant for a refused start: {stderr}"
    );
}
