//! What:
//! The world one control of a refused start stands in:
//! its own `HOME`,
//! `XDG_RUNTIME_DIR` and work folder,
//! the link named `pnpm` that starts the built shadow,
//! and the builders for the programs a test puts on `PATH`.
//! Why:
//! Every control here is about what a person reads when the shadow could not start a program,
//! so each test needs a `PATH` of its own,
//! a folder of its own to write that program into,
//! and nothing of this machine's environment to steer it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-refused-starts-world.ts
//! export type World = { home: string; runtime: string; work: string; shadowFolder: string };
//! export const makeWorld = (): World => { ... };
//! export const run = (world: World, entries: string[], args: string[]): Output => { ... };
//! ```

/// Imports the file-system module,
/// which writes the fixture programs these controls start.
/// Why:
/// Every state here is a file of a particular kind and mode,
/// so each test makes that file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// The test names its own open copy through its descriptor in procfs.
use std::os::fd::AsRawFd;
/// Imports two helpers:
/// `PermissionsExt` adds `from_mode` to a set of permissions,
/// so a mode such as `0o755` can be built,
/// and `symlink` makes the link named `pnpm` that starts the shadow.
/// Why:
/// A start's answer is decided by the file's mode,
/// and the shadow only acts as `pnpm` when it is started under that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Imports the borrowed and the owned path type:
/// the borrowed one's sibling is `&str`,
/// which cannot carry a path's bytes,
/// and the owned one's sibling is `String`.
/// Why:
/// The builders lend a folder and answer a path the tests keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node uses one string type for both.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the builder that starts the shadow and the captured answer every control reads.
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

/// The built `pnpm-shadow` binary,
/// which Cargo builds before it runs these tests.
pub(crate) const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// Where these tests' scratch goes:
/// the package's build directory,
/// never the system temporary directory.
pub(crate) const SCRATCH_ROOT: &str = env!("CARGO_TARGET_TMPDIR");

/// The name the shadow answers to,
/// which is also the name of every program these tests put on `PATH`.
pub(crate) const TOOL: &str = "pnpm";

/// What the stand-in for the real `pnpm` prints first,
/// so a test can tell its output from the shadow's.
pub(crate) const STAND_IN_MARKER: &str = "stand-in-pnpm-ran";

/// The code the stand-in exits with:
/// a number no default maps to,
/// so a pass-through is visible.
pub(crate) const STAND_IN_EXIT_CODE: i32 = 9;

/// The arguments of a run that the shadow passes straight to the real tool,
/// which is the start that replaces the shadow's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASS_THROUGH_ARGUMENTS = ['run', 'task'];
/// ```
pub(crate) const PASS_THROUGH_ARGUMENTS: &[&str] = &["run", "task"];

/// The argument of a run that keeps the shadow alive to print the notice,
/// so the start of the real tool is a child rather than a replacement.
pub(crate) const VERSION_ARGUMENT: &str = "--version";

/// What:
/// `const START_ARGUMENTS: [&[&str]; 2]` holds the argument lists that reach the shadow's two start sites:
/// a pass-through run replaces the shadow with the tool,
/// and a version request starts it as a child.
/// Why:
/// Both sites build the sentence for a start that did not happen,
/// and a control over one of them alone would pass with the other left silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_ARGUMENTS = [['run', 'task'], ['--version']];
/// ```
pub(crate) const START_ARGUMENTS: [&[&str]; 2] = [PASS_THROUGH_ARGUMENTS, &[VERSION_ARGUMENT]];

/// The interpreter a shell program names when it needs one that is there.
pub(crate) const SHELL_INTERPRETER: &str = "/bin/sh";

/// What:
/// `const RUNNABLE_MODE: u32 = 0o755;` is the mode of a file this account may read and run
/// (`u32` because a file's mode is read as that type;
/// the siblings `u16` and `u64` are other widths for the same number).
/// Why:
/// A start only happens when the file may be read by the program that starts it and run by this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNABLE_MODE = 0o755;
/// ```
pub(crate) const RUNNABLE_MODE: u32 = 0o755;

/// What:
/// `const RUNNABLE_BUT_UNREADABLE_MODE: u32 = 0o111;` is the mode of a file this account may run but not read.
/// Why:
/// The kernel starts a script by reading its first line,
/// and it starts a compiled program through a path that needs no read,
/// so this is the mode that separates those two states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNABLE_BUT_UNREADABLE_MODE = 0o111;
/// ```
pub(crate) const RUNNABLE_BUT_UNREADABLE_MODE: u32 = 0o111;

/// What:
/// `const READABLE_BUT_NOT_RUNNABLE_MODE: u32 = 0o644;` is the mode of a file this account may read but not run.
/// Why:
/// A script whose interpreter has this mode names a program the kernel refuses to start,
/// which is the one state of a denied start a fixture can build without a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READABLE_BUT_NOT_RUNNABLE_MODE = 0o644;
/// ```
pub(crate) const READABLE_BUT_NOT_RUNNABLE_MODE: u32 = 0o644;

/// What:
/// `const LOADER_PATH: &[u8]` is the loader path this machine's `/bin/true` is built to need,
/// written as bytes with the closing zero the binary keeps it with.
/// Why:
/// A compiled program whose loader is not there is one state a start is refused for,
/// and patching that path inside a copy is how a test reaches it without root.
/// The bytes are a copy of what this machine's `/bin/true` holds,
/// and the builder fails loudly when a machine's `/bin/true` names another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_PATH = Buffer.from('/lib64/ld-linux-x86-64.so.2\0', 'latin1');
/// ```
pub(crate) const LOADER_PATH: &[u8] = b"/lib64/ld-linux-x86-64.so.2\x00";

/// What:
/// `const LOADER_PATH_THAT_IS_NOT_THERE: &[u8]` is the same path with its last digit changed,
/// so it is the same length and nothing on the machine answers on it.
/// Why:
/// The kernel reads the loader path out of the binary by offset,
/// so a patch of another length would corrupt the file rather than reach the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_PATH_THAT_IS_NOT_THERE = Buffer.from('/lib64/ld-linux-x86-64.so.3\0', 'latin1');
/// ```
pub(crate) const LOADER_PATH_THAT_IS_NOT_THERE: &[u8] = b"/lib64/ld-linux-x86-64.so.3\x00";

/// What:
/// `struct World` is one test's world:
/// the scratch guard that removes the folder when the test ends,
/// the folder every entry is made in,
/// the `HOME` and `XDG_RUNTIME_DIR` the shadow is given,
/// the folder the shadow is started in,
/// and the folder holding the link named `pnpm`.
/// Why:
/// The shadow must write nothing outside the scratch folder (issue 6873),
/// and every test builds the same world the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { guard: TempDir; root: string; home: string; runtime: string; work: string; shadowFolder: string };
/// ```
pub(crate) struct World {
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
    pub(crate) root: PathBuf,
    /// The `HOME` the shadow is given.
    pub(crate) home: PathBuf,
    /// The `XDG_RUNTIME_DIR` the shadow is given,
    /// which is where its notice handshake and start names go.
    pub(crate) runtime: PathBuf,
    /// The folder the shadow is started in.
    pub(crate) work: PathBuf,
    /// The folder holding the link named `pnpm` that starts the shadow.
    pub(crate) shadow_folder: PathBuf,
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
/// function makeWorld(): World { /* mkdtemp under the build folder, mkdir the four, symlink the shadow */ }
/// ```
pub(crate) fn make_world() -> World {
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
pub(crate) fn a_folder_holding(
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
pub(crate) fn link_the_shadow(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let link: PathBuf = folder.join(TOOL);
    symlink(SHADOW_BINARY, &link).expect("link the shadow as pnpm");
    // What:     The link's own path, which is the program `PATH` names first.
    // Why:      `run` starts the shadow through the world's folder, and this is the file that stands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return link;
    // ```
    return link;
}

/// What:
/// `fn a_program_named(folder: &Path, content: &str, mode: u32) -> PathBuf` writes a file named `pnpm` in `folder`
/// with exactly `content` and exactly `mode`,
/// and answers its path.
/// Why:
/// Every state of a refused start is one file and its mode,
/// so a test says those two things and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramNamed = (folder: string, content: string, mode: number): string => { const file = join(folder, TOOL); writeFileSync(file, content); chmodSync(file, mode); return file; };
/// ```
pub(crate) fn a_program_named(
    folder: &Path,
    content: &str,
    mode: u32,
) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let program: PathBuf = folder.join(TOOL);
    fs::write(&program, content).expect("write the program");
    fs::set_permissions(&program, fs::Permissions::from_mode(mode)).expect("set its mode");
    // What:     The program's own path, which is what the shadow chooses from `PATH` and names in its line.
    // Why:      Every assertion is about a line that names this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return program;
    // ```
    return program;
}

/// What:
/// `const NOT_A_PROGRAM_TEXT: &str = "this file is no program this machine can start\n";` is what a file the kernel
/// will not start holds.
/// Why:
/// The kernel reads neither an interpreter line nor a loader in those bytes,
/// so it answers `Exec format error` for the file,
/// and a shell that is handed the file runs its first word and finds no such command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_A_PROGRAM_TEXT = 'this file is no program this machine can start\n';
/// ```
const NOT_A_PROGRAM_TEXT: &str = "this file is no program this machine can start\n";

/// What:
/// `fn a_program_the_kernel_will_not_start(folder: &Path) -> PathBuf` writes a file named `pnpm` in `folder` that this
/// account may read and run and that holds [`NOT_A_PROGRAM_TEXT`],
/// and answers its path.
/// Why:
/// A file the kernel refuses to start because its bytes are no program is one system answer this crate has no
/// sentence of its own for,
/// and a fixture reaches it without a mount of its own and without a fault injected into a call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramTheKernelWillNotStart = (folder: string): string => aProgramNamed(folder, NOT_A_PROGRAM_TEXT, RUNNABLE_MODE);
/// ```
pub(crate) fn a_program_the_kernel_will_not_start(folder: &Path) -> PathBuf {
    return a_program_named(folder, NOT_A_PROGRAM_TEXT, RUNNABLE_MODE);
}

/// What:
/// `fn a_script_naming(first_line: &str) -> String` builds the text of a shell program whose first line is
/// `first_line` and whose body prints [`STAND_IN_MARKER`] with the arguments it was given and exits
/// [`STAND_IN_EXIT_CODE`].
/// Why:
/// A refused start's sentence quotes the first line,
/// and a start that works must be tellable from one that did not happen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aScriptNaming = (firstLine: string): string => `${firstLine}\nprintf '${STAND_IN_MARKER} %s\\n' "$*"\nexit ${STAND_IN_EXIT_CODE}\n`;
/// ```
pub(crate) fn a_script_naming(first_line: &str) -> String {
    // What:     The format string puts the first line first, then the stand-in's own line and its exit.
    // Why:      The first line is the only part the kernel reads before the start is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${firstLine}\nprintf '...' "$*"\nexit 9\n`;
    // ```
    return format!(
        "{first_line}\nprintf '{STAND_IN_MARKER} %s\\n' \"$*\"\nexit {STAND_IN_EXIT_CODE}\n"
    );
}

/// What:
/// `fn an_interpreter_this_account_may_not_run(root: &Path) -> PathBuf` writes a program outside the `PATH` folders
/// that a script may name on its first line,
/// leaves it readable and not runnable,
/// and answers its path.
/// Why:
/// A start is refused `Permission denied` when the kernel cannot run the program a script's first line names,
/// and this is the one such state a fixture can build without a mount of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anInterpreterThisAccountMayNotRun = (root: string): string => { const program = join(root, 'interpreter'); writeFileSync(program, '#!/bin/sh\nexit 0\n'); chmodSync(program, READABLE_BUT_NOT_RUNNABLE_MODE); return program; };
/// ```
pub(crate) fn an_interpreter_this_account_may_not_run(root: &Path) -> PathBuf {
    let program: PathBuf = root.join("interpreter");
    // What:     A program of its own, so the kernel reads a real interpreter and refuses it for its mode alone,
    //           and one that says on standard output that it ran, so a repaired start is visible.
    // Why:      The refusal must be about the interpreter, never about a file that is not there, and the control that
    //           repairs the mode has to see it run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(program, '#!/bin/sh\nprintf "interpreter-ran %s\\n" "$*"\nexit 0\n');
    // ```
    fs::write(
        &program,
        format!("#!{SHELL_INTERPRETER}\nprintf 'interpreter-ran %s\\n' \"$*\"\nexit 0\n"),
    )
    .expect("write the interpreter");
    fs::set_permissions(
        &program,
        fs::Permissions::from_mode(READABLE_BUT_NOT_RUNNABLE_MODE),
    )
    .expect("set its mode");
    // What:     The interpreter's own path, which the test puts on the script's first line.
    // Why:      The fixture script has to name this very file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return program;
    // ```
    return program;
}

/// What:
/// `fn a_program_whose_loader_is_missing(folder: &Path, mode: u32) -> PathBuf` copies this machine's `/bin/true`
/// into `folder` under the name `pnpm`,
/// replaces the loader path inside the copy with one nothing answers on,
/// gives the copy `mode`,
/// and answers its path.
/// Why:
/// A compiled program whose loader is not there is a state a fixture reaches without root,
/// and the mode decides whether the sentence can read the file's first line to say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramWhoseLoaderIsMissing = (folder: string, mode: number): string => { const bytes = readFileSync('/bin/true'); /* replace LOADER_PATH with LOADER_PATH_THAT_IS_NOT_THERE */ writeFileSync(join(folder, TOOL), bytes); chmodSync(..., mode); return candidate; };
/// ```
pub(crate) fn a_program_whose_loader_is_missing(
    folder: &Path,
    mode: u32,
) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    // What:     `let mut bytes: Vec<u8>` is a growable list of bytes this function writes into later; `mut` says the
    //           binding may be changed after it is made, and `Vec<u8>` is the owned list (its borrowed sibling is
    //           `&[u8]`).
    // Why:      The loader path inside the copy is overwritten in place, which needs a value this function may change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes: Buffer = readFileSync('/bin/true');
    // ```
    let mut bytes: Vec<u8> =
        fs::read("/bin/true").expect("read a compiled program of this machine");
    // What:     `let mut found_at: Option<usize> = None` starts the answer as the absent case of `Option`, which is
    //           "the loader path stands nowhere in these bytes".
    // Why:      A machine whose `/bin/true` is static, or is built for another loader path, has no such bytes, and a
    //           patched copy of it would then answer something other than `ENOENT`.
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
    // What:     The condition keeps the window inside the bytes: `offset + LOADER_PATH.len()` may reach the end but
    //           not pass it.
    // Why:      A window that ran past the end would not be a comparison of the same length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (offset + LOADER_PATH.length <= bytes.length) {
    // ```
    while offset + LOADER_PATH.len() <= bytes.len() {
        // What:     `&bytes[offset..window_end]` lends that window of bytes, and the comparison asks whether it is the
        //           loader path itself.
        // Why:      The first window equal to the loader path is where the patch lands.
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
    //           answers on; the two constants have the same length, so the ranges line up.
    // Why:      The copy has to stay a valid program of the same shape, and only the loader path inside it changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(LOADER_PATH_THAT_IS_NOT_THERE, start);
    // ```
    bytes[start..end].copy_from_slice(LOADER_PATH_THAT_IS_NOT_THERE);
    fs::write(&candidate, bytes).expect("write the patched copy");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(mode)).expect("set its mode");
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
/// `fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf` writes a shell program named `pnpm` in `folder`
/// that prints [`STAND_IN_MARKER`] with its arguments and exits [`STAND_IN_EXIT_CODE`].
/// Why:
/// The control against over-printing needs a start that works,
/// and this is the program it starts.
/// It is a stand-in written here,
/// not a capture of any pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aStandIn = (folder: string): string => aProgramNamed(folder, aScriptNaming('#!/bin/sh'), RUNNABLE_MODE);
/// ```
pub(crate) fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf {
    // What:     The same program `a_script_naming` builds, with a first line any machine answers on.
    // Why:      A working start must print nothing of a refused one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return aProgramNamed(folder, aScriptNaming('#!/bin/sh'), RUNNABLE_MODE);
    // ```
    return a_program_named(
        folder,
        &a_script_naming(&format!("#!{SHELL_INTERPRETER}")),
        RUNNABLE_MODE,
    );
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
pub(crate) fn run(
    world: &World,
    entries: &[PathBuf],
    arguments: &[&str],
) -> Output {
    // What:     `Vec::new()` starts an empty growable list, which the loop fills with the text of each entry.
    // Why:      `PATH` is one string of entries joined by `:`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts: string[] = [];
    // ```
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
    // Why:      Every control reads the lines off standard error, the tool's own output off standard output, and the
    //           code off the status.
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
/// Every control below reads the lines a person reads,
/// and those lines are on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderrOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
pub(crate) fn stderr_of(output: &Output) -> String {
    // What:     `String::from_utf8_lossy(&output.stderr)` reads the captured bytes as text, replacing any byte that
    //           is not valid text with a marker; `.to_string()` copies the borrowed result into owned text.
    // Why:      The lines are this crate's own and are text, and the lossy read keeps a failure readable if one is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stderr.toString('utf8');
    // ```
    return String::from_utf8_lossy(&output.stderr).to_string();
}

/// What:
/// `fn stdout_of(output: &Output) -> String` answers the standard output of one run as text.
/// Why:
/// A working start says so on standard output,
/// and the control against over-printing reads both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stdoutOf = (output: Output): string => output.stdout.toString('utf8');
/// ```
pub(crate) fn stdout_of(output: &Output) -> String {
    // What:     The same lossy read for the other stream.
    // Why:      The control compares text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stdout.toString('utf8');
    // ```
    return String::from_utf8_lossy(&output.stdout).to_string();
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
pub(crate) fn the_path_of(world: &World) -> Vec<PathBuf> {
    // What:     `world.shadow_folder.clone()` copies the folder's path so the list owns one while the world keeps its
    //           own, and `vec![...]` builds a one-element list holding that copy.
    // Why:      The entry a test adds comes after the shadow, as it does on a real machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [world.shadowFolder];
    // ```
    return vec![world.shadow_folder.clone()];
}

/// Removing the copy's name leaves the file accessible until the test drops this handle.
pub(crate) struct AVanishedShadow {
    pub(crate) entry: PathBuf,
    _alive: fs::File,
}

/// Hold a readable shadow behind a name that the PATH search cannot resolve.
/// A child can open the descriptor link after the original name has gone.
pub(crate) fn a_shadow_that_vanished_behind_its_name(world: &World) -> AVanishedShadow {
    let folder: PathBuf = a_folder_holding("vanishing", &world.root);
    let the_copy: PathBuf = folder.join("pnpm-fell-off-its-name");
    fs::copy(SHADOW_BINARY, &the_copy).expect("copy the built shadow");
    fs::set_permissions(&the_copy, fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("give the copy a mode this account may read and run");
    let alive: fs::File = fs::File::open(&the_copy).expect("hold the copy open");
    fs::remove_file(&the_copy).expect("take the copy's own name away");
    // The kernel follows the descriptor directly. Canonicalization would need the
    // original path, which is now missing. Neither changes during either command.
    let entry: PathBuf = a_folder_holding("entry-vanished", &world.root);
    let link: PathBuf = entry.join(TOOL);
    let target: String = format!("/proc/{}/fd/{}", std::process::id(), alive.as_raw_fd());
    symlink(&target, &link).expect("link the tool's name to the copy this test still holds");
    return AVanishedShadow {
        entry,
        _alive: alive,
    };
}
