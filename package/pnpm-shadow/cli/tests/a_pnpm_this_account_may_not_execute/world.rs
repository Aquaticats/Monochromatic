//! What:
//! The world the `tests/a_pnpm_this_account_may_not_execute.rs` controls run in:
//! a scratch folder of the controls' own,
//! a link named `pnpm` to the built shadow,
//! one `PATH` folder per program the controls put on it,
//! and the command that starts the shadow through that `PATH`.
//! Why:
//! Issue 6752 is about which candidate the search picks,
//! so a control has to show two candidates of the same name and say which one ran.
//! The folder is the controls' own,
//! under a scratch root they share with nothing else,
//! so no other control of this crate can put a file where these read one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // world.ts
//! export function makeWorld(): World { ... }
//! export function aProgramNamedPnpm(folder: string, mode: number, marker: string): string { ... }
//! export function run(world: World, entries: string[]): Output { ... }
//! ```

/// Imports the file-system helpers that build the entries.
use std::fs;
/// Imports the trait that reads a file's owner number,
/// which tells whether this suite runs as root.
use std::os::unix::fs::MetadataExt;
/// Imports the link helper and the mode helper.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the command builder,
/// which starts the shadow,
/// and the output it captures.
use std::process::{
    Command,
    Output,
};

/// What:
/// `const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");` is the path Cargo built the program to,
/// handed in at compile time as text borrowed from the binary (sibling:
/// `String`,
/// the owned kind).
/// Why:
/// A control starts the real program,
/// so it has to name the file Cargo built rather than a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_BINARY = process.env.CARGO_BIN_EXE_pnpm_shadow;
/// ```
pub(crate) const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// What:
/// `const TOOL: &str = "pnpm";` is the name the shadow answers to and the name of every program these controls put
/// on `PATH`.
/// Why:
/// The shadow's lookup searches for this one name,
/// and the start of the shadow itself depends on being started under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL = 'pnpm';
/// ```
pub(crate) const TOOL: &str = "pnpm";

/// What:
/// `const ARGUMENTS: [&str; 2] = ["run", "task"];` is a fixed list of two borrowed texts (sibling:
/// `Vec<&str>`,
/// the growable list),
/// a command word pnpm knows and the task it names.
/// Why:
/// `run` is a command the shadow warns about nothing and names no version for,
/// so the shadow hands itself over to the program it found,
/// and the program's own output and status are the run's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARGUMENTS = ['run', 'task'];
/// ```
pub(crate) const ARGUMENTS: [&str; 2] = ["run", "task"];

/// What:
/// `const FIRST_MARKER: &str = "first-pnpm-ran";` is the word the first candidate prints before its arguments.
/// Why:
/// The controls tell which of two programs of the same name ran by the line each prints,
/// and this one is the candidate under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_MARKER = 'first-pnpm-ran';
/// ```
pub(crate) const FIRST_MARKER: &str = "first-pnpm-ran";

/// What:
/// `const STAND_IN_MARKER: &str = "stand-in-pnpm-ran";` is the word the working program prints.
/// Why:
/// It is the program behind the candidate,
/// so a run that printed this line found the working one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_MARKER = 'stand-in-pnpm-ran';
/// ```
pub(crate) const STAND_IN_MARKER: &str = "stand-in-pnpm-ran";

/// What:
/// `const RUN_STATUS: i32 = 0;` is the code both stand-ins exit with,
/// a signed 32-bit integer (siblings:
/// `u8`,
/// `i64`).
/// Why:
/// The controls read the caller's status as proof that the stand-in ran,
/// and `i32` because that is the type an exit status is compared as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_STATUS = 0;
/// ```
pub(crate) const RUN_STATUS: i32 = 0;

/// What:
/// `const RUNNABLE_MODE: u32 = 0o755;` is a mode whose owner's execute bit is set,
/// written in base 8,
/// as an unsigned 32-bit integer (siblings:
/// `u16`,
/// `u64`).
/// Why:
/// This is the mode of a file the account that made it may run,
/// which the second control needs to show that the search still starts what it may run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNABLE_MODE = 0o755;
/// ```
pub(crate) const RUNNABLE_MODE: u32 = 0o755;

/// What:
/// `const EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE: u32 = 0o010;` is mode `0010`:
/// the file's group holds the execute bit,
/// and its owner holds no execute bit at all.
/// Why:
/// This is the state issue 6752 was filed about:
/// one execute bit is set,
/// so a test of "any execute bit" says yes,
/// while the account that owns the file may not run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE = 0o010;
/// ```
pub(crate) const EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE: u32 = 0o010;

/// What:
/// `const SCRATCH_ROOT: &str = concat!(...);` is the folder these controls make their worlds in,
/// built at compile time from the build directory Cargo hands the tests.
/// Why:
/// Scratch goes beside the build output and never under the system temporary directory,
/// and a root of its own keeps every folder of these controls away from the other controls' folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_ROOT = `${CARGO_TARGET_TMPDIR}/a-pnpm-this-account-may-not-execute`;
/// ```
pub(crate) const SCRATCH_ROOT: &str = concat!(
    env!("CARGO_TARGET_TMPDIR"),
    "/a-pnpm-this-account-may-not-execute"
);

/// What:
/// `pub(crate) struct World` is one control's world:
/// the scratch guard that removes the folder when the control ends,
/// the folder every entry is made in,
/// the `HOME` the shadow is given,
/// the folder the shadow is started in,
/// and the folder that holds the link named `pnpm` to the built shadow.
/// Why:
/// The shadow must write nothing outside a folder of the control's own,
/// and every control builds the same arrangement the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { guard: TempDir; root: string; home: string; work: string; shadowFolder: string };
/// ```
pub(crate) struct World {
    /// What:
    /// `_guard: tempfile::TempDir` holds the scratch folder alive until the control ends;
    /// the leading underscore says nothing reads it.
    /// Why:
    /// Dropping a `TempDir` removes its folder,
    /// so a world that dropped it at once would leave the control pointing at nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// guard: TempDir;
    /// ```
    _guard: tempfile::TempDir,
    /// The folder every entry of the world is made in.
    pub(crate) root: PathBuf,
    /// The `HOME` the shadow is given.
    pub(crate) home: PathBuf,
    /// The folder the shadow is started in.
    pub(crate) work: PathBuf,
    /// The folder that holds the link `pnpm` to the built shadow.
    pub(crate) shadow_folder: PathBuf,
}

/// What:
/// `pub(crate) fn the_account_is_root() -> bool` answers whether this test process runs as root.
/// Why:
/// Root may execute any file that carries at least one execute bit,
/// whatever the owner's own bits say,
/// so the mode `0010` candidate denies root nothing and the control would describe no account at all.
/// A control that cannot make its state says so instead of passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAccountIsRoot(): boolean { return fs.statSync('/proc/self').uid === 0; }
/// ```
pub(crate) fn the_account_is_root() -> bool {
    // What:     `/proc/self` is a link to this process's own folder in `/proc`, and `.uid()` reads the owner number
    // of that folder, which the kernel gives the process's effective user; `.expect(...)` stops the control with the
    // given sentence when the read fails.
    // Why:      One read answers the question, with no library call and no started program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.statSync('/proc/self').uid === 0;
    // ```
    let owner: u32 = fs::metadata("/proc/self").expect("read /proc/self").uid();
    // What:     `owner == 0` is the tail expression, so it is the answer.
    // Why:      Only root owns a file as user 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owner === 0;
    // ```
    return owner == 0;
}

/// What:
/// `pub(crate) fn make_world() -> World` makes the scratch root,
/// a scratch folder inside it,
/// the `home` folder,
/// the `work` folder,
/// the `shadow` folder,
/// and the link named `pnpm` to the built shadow./// Why:
/// Every control starts from this one arrangement,
/// so what each control adds is the only thing that differs between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): World { /* mkdir the root, mkdtemp_in, mkdir home/work/shadow, symlink */ }
/// ```
pub(crate) fn make_world() -> World {
    // What:     `.expect(...)` stops the control with the given sentence when the folder cannot be made.
    // Why:      The scratch root has to exist before a folder is made inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(SCRATCH_ROOT, { recursive: true });
    // ```
    fs::create_dir_all(SCRATCH_ROOT).expect("make the scratch root");
    // What:     `tempfile::tempdir_in(...)` makes a folder with a name no other run has, inside the given folder.
    // Why:      A scratch root shared with nothing else still needs one folder per control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard = fs.mkdtempSync(`${SCRATCH_ROOT}/`);
    // ```
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(SCRATCH_ROOT).expect("make a scratch directory");
    // What:     `.path().to_path_buf()` borrows the guard's path and copies it into an owned path (the borrowed
    // sibling is `&Path`).
    // Why:      The world keeps the path after the guard stops being borrowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = String(guard.path());
    // ```
    let root: PathBuf = guard.path().to_path_buf();
    let home: PathBuf = a_folder_holding("home", &root);
    let work: PathBuf = a_folder_holding("work", &root);
    let shadow_folder: PathBuf = a_folder_holding("shadow", &root);
    link_the_shadow(&shadow_folder);
    return World {
        _guard: guard,
        root,
        home,
        work,
        shadow_folder,
    };
}

/// What:
/// `pub(crate) fn a_folder_holding(name: &str, root: &Path) -> PathBuf` makes one `PATH` folder inside `root` and
/// answers its owned path.
/// Why:
/// A `PATH` is a list of folders,
/// and each control builds its list from folders this makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderHolding(name: string, root: string): string { const folder = path.join(root, name); fs.mkdirSync(folder, { recursive: true }); return folder; }
/// ```
pub(crate) fn a_folder_holding(
    name: &str,
    root: &Path,
) -> PathBuf {
    // What:     `root.join(name)` appends one segment to the borrowed folder path and answers an owned one.
    // Why:      The caller keeps the path, so it must not borrow the world.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = path.join(root, name);
    // ```
    let folder: PathBuf = root.join(name);
    fs::create_dir_all(&folder).expect("make a folder");
    return folder;
}

/// What:
/// `pub(crate) fn link_the_shadow(folder: &Path)` puts a symbolic link named `pnpm` to the built shadow in `folder`.
/// Why:
/// The shadow answers to the name it was started as,
/// so this link is how a control starts the shadow in shadow mode,
/// and the same link standing on `PATH` is the entry the shadow passes over as itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTheShadow(folder: string): void { fs.symlinkSync(SHADOW_BINARY, path.join(folder, TOOL)); }
/// ```
pub(crate) fn link_the_shadow(folder: &Path) {
    // What:     `folder.join(TOOL)` is the path the link stands at, and `symlink(target, link)` makes it.
    // Why:      The link carries the tool's name while its target is the built binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.symlinkSync(SHADOW_BINARY, path.join(folder, TOOL));
    // ```
    let link: PathBuf = folder.join(TOOL);
    symlink(SHADOW_BINARY, &link).expect("link the shadow as pnpm");
}

/// What:
/// `pub(crate) fn a_program_named_pnpm(folder: &Path, mode: u32, marker: &str) -> PathBuf` writes a shell script
/// named `pnpm` in `folder` that prints `marker` with the arguments it was given and ends with [`RUN_STATUS`],
/// sets its mode to `mode`,
/// and answers its path.
/// Why:
/// This is a stand-in written here,
/// not a capture of any pnpm:
/// it exists so a control can see which of two programs of the same name ran,
/// and so one of them can be given a mode this account may not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProgramNamedPnpm(folder: string, mode: number, marker: string): string { const file = path.join(folder, TOOL); fs.writeFileSync(file, script); fs.chmodSync(file, mode); return file; }
/// ```
pub(crate) fn a_program_named_pnpm(
    folder: &Path,
    mode: u32,
    marker: &str,
) -> PathBuf {
    // What:     `folder.join(TOOL)` is the path the program stands at.
    // Why:      Both programs of a world carry the tool's name, which is what the search looks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = path.join(folder, TOOL);
    // ```
    let program: PathBuf = folder.join(TOOL);
    // What:     `format!` builds the script's text: a shell line that prints the marker and the arguments, then a line
    // that ends with the status. `%s` is printf's placeholder for the marker and the arguments, and `\\n` is a
    // backslash and an `n` in the script, which the shell's own printf turns into a line end.
    // Why:      The script's own bytes are what the shell reads, so the format has to survive two readings.
    // Gotcha:   A literal `%` in a Rust format string is a plain `%`: `%%` would put two of them in the script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\nprintf '%s\\n' "${marker} $*"\nexit ${RUN_STATUS}\n`;
    // ```
    let script: String = format!("#!/bin/sh\nprintf '%s\\n' \"{marker} $*\"\nexit {RUN_STATUS}\n");
    fs::write(&program, script).expect("write a program named pnpm");
    // What:     `std::fs::Permissions::from_mode(mode)` builds the permissions value the mode number names, and
    // `set_permissions` gives it to the file.
    // Why:      The mode is the whole state a control is about:
    // whether this account may run the file or not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(program, mode);
    // ```
    fs::set_permissions(&program, std::fs::Permissions::from_mode(mode))
        .expect("set the program's mode");
    return program;
}

/// What:
/// `pub(crate) fn run(world: &World, entries: &[PathBuf]) -> Output` starts the shadow through the world's link with
/// a `PATH` of `entries`,
/// the world's `HOME` and nothing else in the environment,
/// and captures the run's three answers.
/// Why:
/// The environment is emptied because a variable this test process inherited could steer the shadow,
/// and the `HOME` is the world's own so that no start of the shadow writes outside the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(world: World, entries: string[]): Output {
///   return spawnSync(path.join(world.shadowFolder, TOOL), ARGUMENTS, { cwd: world.work, env: { PATH: entries.join(':'), HOME: world.home }, encoding: 'utf8' });
/// }
/// ```
pub(crate) fn run(
    world: &World,
    entries: &[PathBuf],
) -> Output {
    // What:     `Vec::new()` starts an empty growable list of the entries as text.
    // Why:      The `PATH` value is text, and a path is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts: string[] = [];
    // ```
    let mut texts: Vec<String> = Vec::new();
    for entry in entries {
        // What:     `.display().to_string()` renders the path for a person and copies it into owned text.
        // Why:      The scratch paths these controls build are valid text, and a `PATH` value is a string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // texts.push(entry);
        // ```
        texts.push(entry.display().to_string());
    }
    // What:     `.join(":")` puts the platform's `PATH` separator between the entries and answers one text.
    // Why:      The shadow splits the value the way this platform writes a list of folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable = texts.join(':');
    // ```
    let path_variable: String = texts.join(":");
    // What:     `Command::new(...)` builds a program start, `.args(...)` gives it the arguments as a list of borrowed
    // texts, and `.current_dir(...)` sets the folder it stands in.
    // Why:      The shadow is started the way a person's shell starts it:
    // through the link named `pnpm`, with the arguments untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(world.shadowFolder + '/' + TOOL, ARGUMENTS, { cwd: world.work });
    // ```
    let mut command: Command = Command::new(world.shadow_folder.join(TOOL));
    command.args(ARGUMENTS);
    command.current_dir(&world.work);
    // What:     `.env_clear()` takes every inherited variable away, `.env(name, value)` puts one back, and
    // `.output()` runs the program to its end and captures its output.
    // Why:      A variable this test process inherited could steer the shadow,
    // and the control needs the run's own output and status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnSync(command.program, command.args, { cwd: command.cwd, env: { PATH: pathVariable, HOME: world.home }, encoding: 'utf8' });
    // return child;
    // ```
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", &world.home);
    return command.output().expect("start the shadow");
}
