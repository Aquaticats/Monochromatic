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
        "#!/bin/sh\necho \"{FAKE_MARKER} $@\"\nif [ \"${{{KILL_VARIABLE}:-}}\" = 1 ]; then kill -TERM $$; fi\nif [ \"$1\" = nested ]; then pnpm inner; fi\nexit \"${{{EXIT_VARIABLE}:-0}}\"\n"
    );
    std::fs::write(&fake, script).expect("write the fake pnpm");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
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
        "packages: []\n",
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
