//! What:
//! The disposable world a `tests/shim.rs` test runs in:
//! a scratch folder under the build output,
//! a link named `pnpm` to the built shadow,
//! a fake real pnpm that prints a known marker,
//! and a workspace directory to run in.
//! Why:
//! Every test needs the same arrangement and differs only in what it asks pnpm to do,
//! so one builder keeps them from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type World = { guard: TempDir; shadowDirectory: string; fakeDirectory: string; workspace: string };
//! function makeWorld(): World { /* create the three folders, link the shadow, write the fake pnpm */ }
//! ```

/// What:
/// `use std::ffi::{OsStr, OsString};` imports two operating-system text types:
/// `OsStr` is a borrowed view of a value's bytes (siblings:
/// `&str`,
/// which must be valid UTF-8,
/// and `&[u8]`,
/// which carries no path meaning),
/// and `OsString` is the owned one (siblings:
/// `String`,
/// `Vec<u8>`).
/// Why:
/// A `PATH` value may hold bytes that are not valid UTF-8,
/// and the tests here have to hand the shadow exactly such a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: Node's `process.env` values are always strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Imports the link helper and the executable-mode helper.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Imports the two proofs a loop-guard value can carry,
/// so a control writes a guard with the crate's own vocabulary.
/// Why:
/// A guard counts only for the process its writer names,
/// and which process that is depends on how the writer started the next instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuardKind } from 'pnpm-shadow/guard';
/// ```
use pnpm_shadow::guard::GuardKind;

/// What:
/// `use std::os::unix::ffi::OsStringExt;` imports a trait that adds `from_vec` to `OsString`,
/// which builds operating-system text from a list of bytes.
/// Why:
/// It is the one way to write a `PATH` value holding a byte that is not valid text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node cannot build an environment value from raw bytes.
/// ```
use std::os::unix::ffi::OsStringExt;
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder and its captured output.
use std::process::{
    Command,
    Output,
};

/// The built `pnpm-shadow` binary,
/// which Cargo builds before running these tests.
pub(crate) const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// Where integration-test scratch goes:
/// the package's build directory,
/// never the system temporary directory.
const SCRATCH_ROOT: &str = env!("CARGO_TARGET_TMPDIR");

/// What the fake pnpm prints first,
/// so the tests can tell its output from the shadow's.
pub(crate) const FAKE_MARKER: &str = "fake-pnpm-ran";

/// The fake pnpm's exit code,
/// taken from the environment variable of this name.
pub(crate) const EXIT_VARIABLE: &str = "FAKE_PNPM_EXIT";

/// When this variable is `1` the fake pnpm kills itself with SIGTERM after printing.
pub(crate) const KILL_VARIABLE: &str = "FAKE_PNPM_KILL";

/// The number of the termination signal on Linux and macOS,
/// written once and named.
pub(crate) const SIGTERM_NUMBER: i32 = 15;

/// An exit code no default maps to,
/// so a pass-through is visible.
pub(crate) const DISTINCT_EXIT_CODE: i32 = 9;

/// What:
/// `const RUNNABLE_MODE: u32 = 0o755;` is the mode of a file this account may read,
/// write and run
/// (`u32` is the width a file's mode is read as;
/// the siblings `u16` and `u64` would hold the value too).
/// Why:
/// A program is started only when the account may read it and run it,
/// and two programs here are written by a test rather than taken from the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNABLE_MODE = 0o755;
/// ```
pub(crate) const RUNNABLE_MODE: u32 = 0o755;

/// What:
/// `const NO_FORMAT_DIRECTORY: &str = "no-format";` names the world folder holding a `pnpm` whose bytes are no program
/// and carry no interpreter line.
/// Why:
/// The name says what stands there,
/// so a failing control reads as the state it is about.
const NO_FORMAT_DIRECTORY: &str = "no-format";

/// `const SHELL: &str = "/bin/sh";` is the shell a control starts the shadow through when it forges a loop-guard
/// value.
/// Why:
/// The guard's process id has to be the shadow's own id (after an `exec`) or its parent's (a spawn),
/// and only a program that stands between the test and the shadow can make those agree.
const SHELL: &str = "/bin/sh";

/// What:
/// `const FIRST_TRIED_PATH: &str = "/fake/pnpm-one";` and [`SECOND_TRIED_PATH`] are the two paths a forged guard
/// records as candidates the chain already picked.
/// Why:
/// The stop line names every one of them,
/// separated by a comma and a space,
/// so two of them pin that join as well as the words around it.
pub(crate) const FIRST_TRIED_PATH: &str = "/fake/pnpm-one";

/// The second path a forged guard records as already tried.
pub(crate) const SECOND_TRIED_PATH: &str = "/nowhere/pnpm-two";

/// One test world:
/// a directory holding the shadow linked as `pnpm`,
/// a directory holding the fake real pnpm,
/// a workspace directory to run in,
/// and the home and runtime folders every run of the shadow is given.
pub(crate) struct World {
    _guard: tempfile::TempDir,
    pub(crate) shadow_directory: PathBuf,
    pub(crate) fake_directory: PathBuf,
    pub(crate) workspace: PathBuf,
    /// What:
    /// the `HOME` every run of the shadow is given.
    /// Why:
    /// `start_name_directory` falls back on `$HOME/.cache`,
    /// which is the person's own folder whenever `HOME` is not the fixture's (issue 6873).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly home: string;
    /// ```
    pub(crate) home: PathBuf,
    /// What:
    /// the `XDG_RUNTIME_DIR` every run of the shadow is given.
    /// Why:
    /// a start's folder and the notice handshake's markers live there,
    /// and the person's own runtime folder is a folder of the account's (issue 6873).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly runtime: string;
    /// ```
    pub(crate) runtime: PathBuf,
}

pub(crate) fn make_world() -> World {
    std::fs::create_dir_all(SCRATCH_ROOT).expect("make the scratch root");
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(SCRATCH_ROOT).expect("make a scratch directory");
    let shadow_directory: PathBuf = guard.path().join("shadow");
    let fake_directory: PathBuf = guard.path().join("fake");
    let workspace: PathBuf = guard.path().join("workspace");
    // What: `fs::write(path, "")` makes an empty workspace file at the top of the world.
    // Why: the shim looks for a workspace in every folder above the one it is started in.
    //      Where Cargo builds inside this repository that search would end at the repository's own file,
    //      which names a store folder that the shim then hands to pnpm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(guard.path, 'pnpm-workspace.yaml'), '');
    // ```
    std::fs::write(guard.path().join("pnpm-workspace.yaml"), "")
        .expect("write the workspace file that bounds the world");
    // What: the home and runtime folders the shadow is given, beside the three above.
    // Why: a run that was given neither would make its start's folder in the person's own runtime or cache folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(guard.path, 'home');
    // const runtime = join(guard.path, 'run');
    // ```
    let home: PathBuf = guard.path().join("home");
    let runtime: PathBuf = guard.path().join("run");
    // What: every folder the world holds is made here, one entry per line.
    // Why: one list is the whole set, so a folder a later test needs is added in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of [shadowDirectory, fakeDirectory, workspace, home, runtime]) mkdirSync(directory, { recursive: true });
    // ```
    for directory in [
        &shadow_directory,
        &fake_directory,
        &workspace,
        &home,
        &runtime,
    ] {
        std::fs::create_dir_all(directory).expect("make a directory");
    }
    symlink(SHADOW_BINARY, shadow_directory.join("pnpm")).expect("link the shadow as pnpm");

    let fake: PathBuf = fake_directory.join("pnpm");
    let script: String = format!(
        "#!/bin/sh\necho \"{FAKE_MARKER} $@\"\nif [ -n \"${{PNPM_CONFIG_STORE_DIR+set}}\" ]; then echo \"store=$PNPM_CONFIG_STORE_DIR\"; fi\nif [ \"${{{KILL_VARIABLE}:-}}\" = 1 ]; then kill -TERM $$; fi\nif [ \"$1\" = nested ]; then pnpm inner; fi\nexit \"${{{EXIT_VARIABLE}:-0}}\"\n"
    );
    std::fs::write(&fake, script).expect("write the fake pnpm");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("make it executable");
    return World {
        _guard: guard,
        shadow_directory,
        fake_directory,
        workspace,
        home,
        runtime,
    };
}

/// What:
/// `fn a_pnpm_the_kernel_will_not_start(world: &World) -> PathBuf` writes a `pnpm` in a folder of the world's own that
/// holds no byte at all and carries mode [`RUNNABLE_MODE`],
/// and answers that folder so a test can put it on `PATH`.
/// Why:
/// Empty bytes are neither a program header nor an interpreter line,
/// so the kernel answers `ENOEXEC` for every start of the file and finds no shell of the file's own to run instead
/// (issue 6759).
/// No other format this machine knows can be built by writing one file,
/// and no fixture needs one:
/// the state under test is the kernel's answer to a file it cannot start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPnpmTheKernelWillNotStart = (world: World): string => { const folder = join(dirname(world.shadowDirectory), 'no-format'); mkdirSync(folder, { recursive: true }); writeFileSync(join(folder, 'pnpm'), ''); chmodSync(join(folder, 'pnpm'), RUNNABLE_MODE); return folder; };
/// ```
pub(crate) fn a_pnpm_the_kernel_will_not_start(world: &World) -> PathBuf {
    // What: the folder sits beside the folder the shadow's own link is in, so the `PATH` a test builds is the world's
    //       whole list of entries.
    // Why: the world's scratch directory is deleted with every folder under it, so this one needs no cleaning up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(dirname(world.shadowDirectory), 'no-format');
    // mkdirSync(folder, { recursive: true });
    // ```
    let folder: PathBuf = world
        .shadow_directory
        .parent()
        .expect("the shadow folder stands under the world folder")
        .join(NO_FORMAT_DIRECTORY);
    std::fs::create_dir_all(&folder).expect("make the folder of the file no format starts");
    let candidate: PathBuf = folder.join("pnpm");
    // What: an empty file is written, and nothing is appended to it.
    // Why: a single byte of text would already be a first word for a shell to run, which is the old state and not this
    //      one; no bytes at all leave the kernel with nothing to recognise and no interpreter line to follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(candidate, '');
    // ```
    std::fs::write(&candidate, "").expect("write the file no format starts");
    std::fs::set_permissions(&candidate, std::fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("make it executable");
    return folder;
}

pub(crate) fn path_of(directories: &[&Path]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for directory in directories {
        parts.push(directory.to_string_lossy().to_string());
    }
    return parts.join(":");
}

pub(crate) fn run_shadow(
    world: &World,
    path: &str,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    // What: `from_its_own_world` builds the command every helper here starts, with nothing of this test process's
    // environment in it.
    // Why: a variable this process inherited would name a folder of the person's that the shadow reads or writes
    // (issue 6873).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fromItsOwnWorld(world, path).args(arguments).env(EXIT_VARIABLE, String(fakeExit)).output();
    // ```
    return from_its_own_world(world, OsStr::new(path))
        .args(arguments)
        .env(EXIT_VARIABLE, fake_exit.to_string())
        .output()
        .expect("start the shadow");
}

/// What:
/// `fn from_its_own_world` is the command every run of the shadow here starts:
/// the link named `pnpm`,
/// the fixture's workspace,
/// the world's own `HOME` and `XDG_RUNTIME_DIR`,
/// and nothing else.
/// Why:
/// One builder keeps the four helpers from drifting apart,
/// and `env_clear` is what keeps a variable of this test process from reaching the child (issue 6873).
/// The `path` parameter is operating-system text rather than a `String`,
/// so a value whose bytes are not valid UTF-8 is handed on as it is.
/// Its siblings are `String`,
/// which cannot hold those bytes,
/// and `&[u8]`,
/// which carries no path meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromItsOwnWorld(world: World, path: Buffer): ChildProcess { return spawn(join(world.shadowDirectory, 'pnpm'), { cwd: world.workspace, clearEnv: true, env: { PATH: path, HOME: world.home, XDG_RUNTIME_DIR: world.runtime } }); }
/// ```
fn from_its_own_world(
    world: &World,
    path: &OsStr,
) -> Command {
    let mut command: Command = Command::new(world.shadow_directory.join("pnpm"));
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", path);
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    return command;
}

/// What:
/// `fn run_shadow_with_a_path_of_bytes(...)` starts the shadow like `run_shadow`,
/// except that `PATH` is handed as `&OsStr`,
/// the type that can carry bytes which are not valid UTF-8.
/// Why:
/// Issue 6751's shape needs a `PATH` value no text type can spell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShadowWithAPathOfBytes(world: World, path: Buffer, args: string[], fakeExit: number): Output
/// ```
pub(crate) fn run_shadow_with_a_path_of_bytes(
    world: &World,
    path: &OsStr,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    return from_its_own_world(world, path)
        .args(arguments)
        .env(EXIT_VARIABLE, fake_exit.to_string())
        .output()
        .expect("start the shadow");
}

/// What:
/// `fn run_shadow_with_no_path(...)` starts the shadow with the `PATH` variable taken out of its environment.
/// Why:
/// "No list at all" is a state of its own,
/// and no text value can stand for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShadowWithNoPath(world: World, args: string[], fakeExit: number): Output
/// ```
/// What:
/// `fn run_shadow_with_home` starts the shadow in the world but gives it a chosen `HOME` path,
/// so a control can hand it a home reached through a symbolic link.
/// Why:
/// The canonical spelling of the home folder is what the shadow must supply to pnpm,
/// and the world's own home is already the physical path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runShadowWithHome = (world, home, path, args, fakeExit) => spawn(join(world.shadowDirectory, 'pnpm'), args, { cwd: world.workspace, clearEnv: true, env: { PATH: path, HOME: home, XDG_RUNTIME_DIR: world.runtime, FAKE_PNPM_EXIT: String(fakeExit) } });
/// ```
pub(crate) fn run_shadow_with_home(
    world: &World,
    home: &Path,
    path: &str,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    return Command::new(world.shadow_directory.join("pnpm"))
        .args(arguments)
        .current_dir(&world.workspace)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", &world.runtime)
        .env(EXIT_VARIABLE, fake_exit.to_string())
        .output()
        .expect("start the shadow");
}

pub(crate) fn run_shadow_with_no_path(
    world: &World,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    // `env_remove("PATH")` deletes one inherited variable from the child's environment; `.args`, `.current_dir`
    // and `.env` are the builder calls the helpers above already use.
    // What: the same world as `run_shadow`, with the one difference this helper is named for.
    // Why: `PATH` has to be absent rather than empty, so `env_clear` leaves it out and no `env` call puts it back,
    //  and nothing else about the run differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(join(world.shadowDirectory, 'pnpm'), { cwd: world.workspace, clearEnv: true, env: { HOME: world.home, XDG_RUNTIME_DIR: world.runtime } });  // no PATH
    // ```
    let mut command: Command = Command::new(world.shadow_directory.join("pnpm"));
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env(EXIT_VARIABLE, fake_exit.to_string());
    return command.output().expect("start the shadow");
}

/// What:
/// `fn run_through_a_forged_guard(world: &World, path: &str, guard_kind: GuardKind, hops: u32, arguments: &[&str],
/// fake_exit: i32) -> Output` starts the shadow through a small shell that writes a loop-guard value for itself and
/// then either replaces itself with the shadow or runs it as its child.
/// Why:
/// The guard counts only for the process its writer names,
/// so a control that wants a chain to have reached `hops` has to make the writer's id and the shadow's own state
/// agree:
/// the `exec` tail leaves the shell's process id on the shadow,
/// and the other tail leaves the shell in place as the shadow's parent.
/// Both tails hand the shadow the words after its path unchanged,
/// and the second hands on the child's status,
/// so a caller reads the same three streams it reads from a direct start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runThroughAForgedGuard = (world: World, path: string, kind: 'e' | 's', hops: number, args: string[], fakeExit: number): Output =>
///   spawnSync('/bin/sh', ['-c', `PNPM_SHADOW_GUARD=$(printf '${kind}\\n%s\\n${hops}\\n${first}\\n${second}' "$$"); export PNPM_SHADOW_GUARD; ${tail}`, 'pnpm-shadow-forged-guard', shadowPath, ...args], { cwd: world.workspace, clearEnv: true, env: { PATH: path, HOME: world.home, XDG_RUNTIME_DIR: world.runtime, FAKE_PNPM_EXIT: String(fakeExit) } });
/// ```
pub(crate) fn run_through_a_forged_guard(
    world: &World,
    path: &str,
    guard_kind: GuardKind,
    hops: u32,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    // What:     `match guard_kind` picks the one letter the guard's first line carries, and the tail that makes the
    //           letter true of the process that reads it.
    // Why:      The writer's id and the reader's state are one decision, so both come from the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const letter = guardKind === 'exec' ? 'e' : 's';
    // const tail = guardKind === 'exec' ? 'exec "$@"' : '"$@"; exit $?';
    // ```
    let letter: char = match guard_kind {
        GuardKind::Exec => 'e',
        GuardKind::Spawn => 's',
    };
    let tail: &str = match guard_kind {
        GuardKind::Exec => "exec \"$@\"",
        GuardKind::Spawn => "\"$@\"; exit $?",
    };
    // What:     The shell writes the guard from its own process id, which `$$` is, and exports it before the tail runs.
    // Why:      `$$` is the id the guard must name for the tail that follows, and no value the test process could write
    //           would name the shell the shadow becomes or the shell it is started from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `PNPM_SHADOW_GUARD=$(printf '${letter}\\n%s\\n${hops}\\n${first}\\n${second}' "$$"); export PNPM_SHADOW_GUARD; ${tail}`;
    // ```
    let script: String = format!(
        "PNPM_SHADOW_GUARD=$(printf '{letter}\\n%s\\n{hops}\\n{FIRST_TRIED_PATH}\\n{SECOND_TRIED_PATH}' \"$$\"); export PNPM_SHADOW_GUARD; {tail}"
    );
    // What:     `sh -c <script> <a name> <the shadow's path> <the shadow's arguments>` hands the shadow through `"$@"`.
    // Why:      The mode's own name stands where `$0` goes, and the shadow's path is the first word the tail runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn('/bin/sh', ['-c', script, 'pnpm-shadow-forged-guard', join(world.shadowDirectory, 'pnpm'), ...arguments], { cwd: world.workspace, clearEnv: true, env });
    // ```
    let mut command: Command = Command::new(SHELL);
    command
        .arg("-c")
        .arg(&script)
        .arg("pnpm-shadow-forged-guard");
    command.arg(world.shadow_directory.join("pnpm"));
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", path);
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env(EXIT_VARIABLE, fake_exit.to_string());
    return command
        .output()
        .expect("start the shadow through the shell");
}

/// What:
/// `fn a_path_whose_first_entry_is_not_text(entry: &[u8], rest: &str) -> OsString` builds a `PATH` value whose first
/// entry is the given raw bytes and whose remaining entries are the given text.
/// Why:
/// Issue 6751's shape is one entry that is not valid text standing before the entries that hold the tools,
/// and no text type can spell that value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: Buffer = Buffer.concat([Buffer.from(entry), Buffer.from(':'), Buffer.from(rest)]);
/// ```
pub(crate) fn a_path_whose_first_entry_is_not_text(
    entry: &[u8],
    rest: &str,
) -> OsString {
    // What:     `Vec::new()` starts an empty byte buffer;
    // `extend_from_slice` appends a run of bytes to it and `push` appends one byte.
    // Why:      The value is built as bytes because one of its entries is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.concat([Buffer.from(entry), Buffer.from(':'), Buffer.from(rest)]);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(entry);
    // `b':'` is one byte written out as a byte literal: the separator this platform's path list uses.
    bytes.push(b':');
    bytes.extend_from_slice(rest.as_bytes());
    // What:     `OsString::from_vec(bytes)` takes the buffer and answers operating-system text,
    // handing the bytes over without decoding them, so the value arrives as it was built.
    // Why:      This is the value the shadow's environment is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.concat([Buffer.from(entry), Buffer.from(':'), Buffer.from(rest)]);
    // ```
    return OsString::from_vec(bytes);
}

pub(crate) fn write_workspace(
    world: &World,
    manifest: &str,
) {
    std::fs::write(
        world.workspace.join("pnpm-workspace.yaml"),
        "catalog:\n  x: '>=1.0.0'\npackages: []\n",
    )
    .expect("write the marker");
    std::fs::write(world.workspace.join("package.json"), manifest).expect("write the manifest");
}

pub(crate) const LITERAL: &str = r#"{ "dependencies": { "left-pad": "1.3.0" } }"#;
pub(crate) const CLEAN: &str = r#"{ "dependencies": { "x": "catalog:" } }"#;

/// The text the notice prints for `--version`,
/// from the fake's own path.
pub(crate) fn expected_version_line(world: &World) -> String {
    return format!(
        "pnpm-shadow {}, shadowing pnpm at {}\n",
        env!("CARGO_PKG_VERSION"),
        world.fake_directory.join("pnpm").display()
    );
}

/// What:
/// `const LIMITED_RUN_SECONDS: &str = "10";` is how long one timed run of the built shadow may take before
/// `timeout` stops it.
/// Why:
/// The defect under test made the shadow wait forever on a named pipe,
/// so the test needs a bound of its own to turn the hang into a failure.
const LIMITED_RUN_SECONDS: &str = "10";

/// What:
/// `const TIMEOUT_PROGRAM: &str = "/usr/bin/timeout";` is the absolute path of the program that bounds a run.
/// Why:
/// The child receives a `PATH` holding only the fixture's folders,
/// so a bare name could not find `timeout` even when it is installed.
const TIMEOUT_PROGRAM: &str = "/usr/bin/timeout";

/// What:
/// `fn write_a_named_pipe(path: &Path)` makes a named pipe at `path` with the system's `mkfifo`.
/// Why:
/// A named pipe is the special file whose open for reading waits for a writer,
/// which is the state the advisory read must not wait on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeANamedPipe = (path: string): void => { spawnSync('mkfifo', [path]); };
/// ```
pub(crate) fn write_a_named_pipe(path: &Path) {
    // What: `Command::new("mkfifo")` starts the system tool, `.arg(path)` names the entry it makes, and `.status()`
    //       waits for it to finish.
    // Why: The fixture needs a real named pipe, and no standard-library call creates one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = spawnSync('mkfifo', [path]).status;
    // ```
    let status: std::process::ExitStatus = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo refused the path");
}

/// What:
/// `fn run_shadow_limited` starts the built shadow under `timeout` with the world's own environment and status.
/// Why:
/// The same run that normally passes through `run_shadow` would hang the test process when the scan blocks on a
/// named pipe,
/// so this arm bounds the start and hands back what it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runShadowLimited = (world: World, path: string, args: string[], fakeExit: number): Output =>
///   spawnSync('/usr/bin/timeout', ['--kill-after=2s', '10', join(world.shadowDirectory, 'pnpm'), ...args], { cwd: world.workspace, env: { PATH: path, HOME: world.home, XDG_RUNTIME_DIR: world.runtime, FAKE_PNPM_EXIT: String(fakeExit) } });
/// ```
pub(crate) fn run_shadow_limited(
    world: &World,
    path: &str,
    arguments: &[&str],
    fake_exit: i32,
) -> Output {
    // What: `Command::new(TIMEOUT_PROGRAM)` builds a start of `timeout`, which bounds the shadow's whole life.
    // Why: A blocked advisory read would otherwise hold the test suite forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn('/usr/bin/timeout', ['--kill-after=2s', '10', join(world.shadowDirectory, 'pnpm'), ...arguments]);
    // ```
    let mut command: Command = Command::new(TIMEOUT_PROGRAM);
    command.arg("--kill-after=2s");
    command.arg(LIMITED_RUN_SECONDS);
    command.arg(world.shadow_directory.join("pnpm"));
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", path);
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env(EXIT_VARIABLE, fake_exit.to_string());
    // What: `.output()` starts the bounded command and collects its streams and status.
    // Why: The caller reads whether pnpm ran and what the shadow printed before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.output();
    // ```
    return command.output().expect("start the shadow under timeout");
}
