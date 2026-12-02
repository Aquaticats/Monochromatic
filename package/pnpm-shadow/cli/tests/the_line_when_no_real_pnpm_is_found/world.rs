//! What:
//! The world the `tests/the_line_when_no_real_pnpm_is_found.rs` tests run in:
//! a scratch folder of the test's own,
//! a link named `pnpm` to the built shadow,
//! one folder per `PATH` entry the test names,
//! a stand-in for the real `pnpm`,
//! and the command that starts the shadow through a `PATH` of those folders.
//! Why:
//! Every test below differs only in what stands on `PATH`,
//! so one set of builders keeps the arrangements identical and each test reads as its own case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // world.ts
//! export function makeWorld(): World { ... }
//! export function linkTheShadow(folder: string): string { ... }
//! export function run(world: World, entries: string[]): Output { ... }
//! ```

/// Imports the file-system helpers that build the entries.
use std::fs;
/// Imports the link helper and the executable-mode helper.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Imports the loop guard the shadow reads,
/// so a control can leave the value an earlier start leaves.
use pnpm_shadow::guard::{
    GUARD_VARIABLE,
    Guard,
    GuardKind,
    format_guard,
};
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder,
/// which starts the shadow and makes the pipe one test needs,
/// and the output it captures.
use std::process::{
    Command,
    Output,
};

/// The built `pnpm-shadow` binary,
/// which Cargo builds before it runs these tests.
pub(crate) const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// The name the shadow answers to,
/// which is also the name of every entry these tests put on `PATH`.
pub(crate) const TOOL: &str = "pnpm";

/// The file name of the shadow program inside each folder of copies.
pub(crate) const SHADOW_FILE: &str = "pnpm-shadow";

/// Where test scratch goes:
/// the package's build directory,
/// never the system temporary directory.
const SCRATCH_ROOT: &str = env!("CARGO_TARGET_TMPDIR");

/// What the stand-in for the real `pnpm` prints first,
/// so a test can tell its output from the shadow's.
pub(crate) const STAND_IN_MARKER: &str = "stand-in-pnpm-ran";

/// The code the stand-in exits with:
/// a number no default maps to,
/// so a pass-through is visible.
pub(crate) const STAND_IN_EXIT_CODE: i32 = 9;

/// The arguments of a run that the shadow passes straight to the real tool:
/// a command word that makes no manifest warning and names no version or help word,
/// so the shadow replaces itself with the real tool.
pub(crate) const PASS_THROUGH_ARGUMENTS: &[&str] = &["run", "task"];

/// What:
/// `struct World` is one test's world:
/// the scratch guard that removes the folder when the test ends,
/// the folder every entry of the test is made in,
/// the `HOME` the shadow is given,
/// the folder the shadow is started in,
/// and the link named `pnpm` that starts it.
/// Why:
/// The shadow must write nothing outside the scratch folder,
/// so it is given a home and a working folder of the test's own,
/// and every test builds the same three the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { guard: TempDir; root: string; home: string; work: string; shadowFolder: string; link: string };
/// ```
pub(crate) struct World {
    // What:     `_guard` holds the `TempDir` alive for as long as the world lives; the leading underscore says
    // nothing reads it, and dropping it is what removes the folder.
    // Why:      A `TempDir` removes its folder when it is dropped, and a world that dropped it at once would leave
    // the tests pointing at nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guard: TempDir;
    // ```
    _guard: tempfile::TempDir,
    /// The folder the entries and the shadow's folders are made in.
    pub(crate) root: PathBuf,
    /// The `HOME` the shadow is given.
    pub(crate) home: PathBuf,
    /// The folder the shadow is started in.
    pub(crate) work: PathBuf,
    /// The folder that holds the link the shadow is started through.
    pub(crate) shadow_folder: PathBuf,
    /// The link named `pnpm` to the built shadow:
    /// starting it starts the shadow in shadow mode.
    pub(crate) link: PathBuf,
}

/// What:
/// `fn make_world() -> World` makes the scratch folder,
/// its `home`,
/// its `work` and its `shadow` folders,
/// and the link named `pnpm` to the built shadow.
/// Why:
/// Every test starts from this one arrangement,
/// so an entry is all a test has to say about its case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): World { /* mkdtemp, mkdir home/work/shadow, symlink the shadow */ }
/// ```
pub(crate) fn make_world() -> World {
    fs::create_dir_all(SCRATCH_ROOT).expect("make the scratch root");
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(SCRATCH_ROOT).expect("make a scratch directory");
    let root: PathBuf = guard.path().to_path_buf();
    let home: PathBuf = a_folder_holding("home", &root);
    let work: PathBuf = a_folder_holding("work", &root);
    let shadow_folder: PathBuf = a_folder_holding("shadow", &root);
    let link: PathBuf = link_the_shadow(&shadow_folder);
    return World {
        _guard: guard,
        root,
        home,
        work,
        shadow_folder,
        link,
    };
}

/// What:
/// `fn a_folder_holding(kind_name: &str, root: &Path) -> PathBuf` makes one `PATH` entry folder inside `root`
/// and answers its path.
/// Why:
/// A `PATH` is a list of folders,
/// and every test below builds its list from these folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderHolding(kindName: string, root: string): string { return mkdir(join(root, kindName)); }
/// ```
pub(crate) fn a_folder_holding(
    kind_name: &str,
    root: &Path,
) -> PathBuf {
    let folder: PathBuf = root.join(kind_name);
    fs::create_dir_all(&folder).expect("make a folder");
    return folder;
}

/// What:
/// `fn link_the_shadow(folder: &Path) -> PathBuf` puts a symbolic link named `pnpm` to the built shadow in
/// `folder` and answers the link's path.
/// Why:
/// The shadow answers to the name it was started as,
/// so this link is how a test starts the shadow in shadow mode,
/// and the same link standing on `PATH` is a candidate the lookup passes over as this shadow itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linkTheShadow = (folder: string): string => { const link = join(folder, TOOL); symlink(SHADOW_BINARY, link); return link; };
/// ```
pub(crate) fn link_the_shadow(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let link: PathBuf = folder.join(TOOL);
    symlink(SHADOW_BINARY, &link).expect("link the shadow as pnpm");
    return link;
}

/// What:
/// `fn a_dangling_link(folder: &Path) -> PathBuf` puts a symbolic link named `pnpm` in `folder` that leads to a
/// file which is not there,
/// which is what an upgrade in progress leaves behind.
/// Why:
/// The lookup must name it,
/// and today it is passed over with the same one line as every other case (issue 6754).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aDanglingLink = (folder: string): string => { const link = join(folder, TOOL); symlink(join(folder, 'gone'), link); return link; };
/// ```
pub(crate) fn a_dangling_link(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let link: PathBuf = folder.join(TOOL);
    symlink(folder.join("gone"), &link).expect("link a file that is not there");
    return link;
}

/// What:
/// `fn a_link_that_leads_to_itself(folder: &Path) -> PathBuf` puts a symbolic link named `pnpm` in `folder` that
/// points at its own path,
/// so the system answers "too many levels of symbolic links" for it.
/// Why:
/// It is the one entry the system will not describe,
/// which the lookup passes over for a reason of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLinkThatLeadsToItself = (folder: string): string => { const link = join(folder, TOOL); symlink(link, link); return link; };
/// ```
pub(crate) fn a_link_that_leads_to_itself(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let link: PathBuf = folder.join(TOOL);
    symlink(&link, &link).expect("link the name to itself");
    return link;
}

/// What:
/// `fn a_folder_named_the_tool(folder: &Path) -> PathBuf` makes a folder named `pnpm` inside `folder` and answers
/// the folder's path.
/// Why:
/// A folder where a program is expected is a candidate a shell skips,
/// and the line must say that this is what stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aFolderNamedTheTool = (folder: string): string => mkdir(join(folder, TOOL));
/// ```
pub(crate) fn a_folder_named_the_tool(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    fs::create_dir_all(&candidate).expect("make a folder named pnpm");
    return candidate;
}

/// What:
/// `fn a_plain_file(folder: &Path) -> PathBuf` writes a file named `pnpm` in `folder` with mode 0644,
/// which no user may run,
/// and answers its path.
/// Why:
/// It is a program whose execute bit is missing,
/// the third state the issue names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPlainFile = (folder: string): string => { const file = join(folder, TOOL); writeFile(file, '#!/bin/sh\n'); chmod(file, 0o644); return file; };
/// ```
pub(crate) fn a_plain_file(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    fs::write(&candidate, "#!/bin/sh\n").expect("write a file named pnpm");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(0o644))
        .expect("take the execute bits");
    return candidate;
}

/// What:
/// `fn a_pipe(folder: &Path) -> PathBuf` makes a pipe named `pnpm` in `folder` and answers its path.
/// Why:
/// A pipe is neither a file nor a folder,
/// so it is a fourth state the lookup passes over and the line has to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPipe = (folder: string): string => { const pipe = join(folder, TOOL); spawnSync('mkfifo', [pipe]); return pipe; };
/// ```
pub(crate) fn a_pipe(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    // What:     `Command::new("mkfifo").arg(&candidate).status()` runs the system's tool for making a pipe and waits
    // for it to finish.
    // Why:      A pipe cannot be made from the standard library, and a socket's path is capped at about a hundred
    // bytes, which the build folder's scratch paths pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnSync('mkfifo', [candidate]);
    // ```
    let status: std::process::ExitStatus = Command::new("mkfifo")
        .arg(&candidate)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo refused the path");
    return candidate;
}

/// What:
/// `fn a_copy_of_the_shadow(folder: &Path) -> PathBuf` copies the built shadow into `folder` under the name
/// `pnpm-shadow` and links it as `pnpm`,
/// so the entry is a shadow of this family under the tool's name,
/// and answers the link's path.
/// Why:
/// The lookup never starts a shadow,
/// so the copy is passed over for the identity it carries,
/// and the line must say that this is what stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aCopyOfTheShadow = (folder: string): string => { copyFile(SHADOW_BINARY, join(folder, SHADOW_FILE)); chmod(..., 0o755); return symlink(join(folder, SHADOW_FILE), join(folder, TOOL)); };
/// ```
pub(crate) fn a_copy_of_the_shadow(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let copy: PathBuf = folder.join(SHADOW_FILE);
    fs::copy(SHADOW_BINARY, &copy).expect("copy the shadow");
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o755))
        .expect("make the copy executable");
    let link: PathBuf = folder.join(TOOL);
    symlink(&copy, &link).expect("link the copy as pnpm");
    return link;
}

/// What:
/// `fn a_launcher_that_leads_to_a_shadow(folder: &Path, shadow: &Path) -> PathBuf` puts a program named `pnpm` in
/// `folder` with a record beside it that names `shadow`,
/// which is what the toolchain writes beside a launcher.
/// Why:
/// The check follows that record,
/// so this candidate is passed over for a shadow that is not its own bytes,
/// and the line has to say that it leads to one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLauncherThatLeadsToAShadow = (folder: string, shadow: string): string => { copyFile('/usr/bin/true', join(folder, TOOL)); writeFile(join(folder, `${TOOL}.launch`), JSON.stringify({ real: shadow })); return join(folder, TOOL); };
/// ```
pub(crate) fn a_launcher_that_leads_to_a_shadow(
    folder: &Path,
    shadow: &Path,
) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let launcher: PathBuf = folder.join(TOOL);
    // What:     `fs::copy(source, target)` copies a program's bytes and keeps the target's own mode, and
    // `.expect(...)` fails the test when the copy cannot be made.
    // Why:      A launcher is an executable of its own; `/usr/bin/true` stands in for it because the check never runs
    // the program, it reads the record beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync('/usr/bin/true', launcher);
    // ```
    fs::copy("/usr/bin/true", &launcher).expect("copy a program to stand in for the launcher");
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).expect("make it executable");
    // What:     `format!(r#"{{"toolId":"t","lockFile":"/dev/null","real":"{}","scope":"repo"}}"#, shadow.display())`
    // is the record the toolchain writes beside a launcher, with `real` naming the program it starts.
    // Why:      The record is the only thing that makes the launcher lead anywhere, so the fixture needs its shape.
    // Gotcha:   `display()` is lossy for a path whose bytes are not text, which no folder of this test is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(`${launcher}.launch`, JSON.stringify({ toolId: 't', lockFile: '/dev/null', real: shadow, scope: 'repo' }));
    // ```
    let record: String = format!(
        r#"{{"toolId":"t","lockFile":"/dev/null","real":"{}","scope":"repo"}}"#,
        shadow.display()
    );
    fs::write(format!("{}.launch", launcher.display()), record).expect("write the launcher record");
    return launcher;
}

/// What:
/// `fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf` writes a shell script named `pnpm` in `folder`
/// that prints [`STAND_IN_MARKER`] with the arguments it was given and exits with [`STAND_IN_EXIT_CODE`],
/// and answers its path.
/// Why:
/// This is a stand-in written here,
/// not a capture of any pnpm:
/// it exists to show that a candidate behind a passed-over entry is run,
/// with its own output and its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aStandIn = (folder: string): string => { const file = join(folder, TOOL); writeFile(file, script); chmod(file, 0o755); return file; };
/// ```
pub(crate) fn a_stand_in_for_the_real_tool(folder: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("make a folder");
    let candidate: PathBuf = folder.join(TOOL);
    let script: String =
        format!("#!/bin/sh\nprintf '{STAND_IN_MARKER} %s\\n' \"$*\"\nexit {STAND_IN_EXIT_CODE}\n");
    fs::write(&candidate, script).expect("write the stand-in");
    fs::set_permissions(&candidate, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return candidate;
}

/// What:
/// `fn run_after_an_earlier_start(world: &World, entries: &[PathBuf], already_tried: &Path) -> Output` starts the
/// shadow as the direct child of this test process with the loop guard of an earlier start that had already picked
/// `already_tried`.
/// Why:
/// The guard is what makes an entry the search must pass over and name,
/// and only the direct child of the process that wrote it honours it,
/// so the test has to write it for itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runAfterAnEarlierStart = (world: World, entries: string[], alreadyTried: string): Output =>
///   spawnSync(world.link, PASS_THROUGH_ARGUMENTS, { env: { ...envOf(entries), PNPM_SHADOW_GUARD: formatGuard({ kind: 's', pid: process.pid, hops: 1, skipped: [alreadyTried] }) } });
/// ```
pub(crate) fn run_after_an_earlier_start(
    world: &World,
    entries: &[PathBuf],
    already_tried: &Path,
) -> Output {
    // What:     `format_guard(&Guard { ... })` writes the value an earlier instance leaves for the child its candidate
    // starts: `s` for a spawn, the writing process's id, the hop count, then one resolved path per line.
    // Why:      The value is the crate's own, so the test cannot write a shape the shadow would refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard: string = formatGuard({ kind: 's', pid: process.pid, hops: 1, skipped: [alreadyTried] });
    // ```
    let guard: String = format_guard(&Guard {
        kind: GuardKind::Spawn,
        pid: std::process::id(),
        hops: 1,
        skipped: vec![already_tried.to_path_buf()],
    });
    return start(&world.link, entries, &world.home, &world.work)
        .env(GUARD_VARIABLE, guard)
        .output()
        .expect("start the shadow");
}

/// What:
/// `fn run(world: &World, entries: &[PathBuf]) -> Output` starts the shadow through the world's link with a
/// `PATH` of `entries` and nothing else but the world's `HOME`,
/// and captures the three answers.
/// Why:
/// The environment is emptied because a variable this test process inherited could steer the shadow,
/// and the `HOME` is the world's own so no start of the shadow writes outside the scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = (world: World, entries: string[]): Output =>
///   spawnSync(world.link, PASS_THROUGH_ARGUMENTS, { cwd: world.work, env: { PATH: entries.join(':'), HOME: world.home } });
/// ```
pub(crate) fn run(
    world: &World,
    entries: &[PathBuf],
) -> Output {
    return start(&world.link, entries, &world.home, &world.work)
        .output()
        .expect("start the shadow");
}

/// What:
/// `fn start(link: &Path, entries: &[PathBuf], home: &Path, work: &Path) -> Command` is the command that starts the
/// shadow through `link` in an emptied environment holding a `PATH` of `entries` and the given `HOME`,
/// standing in `work`.
/// Why:
/// Every control starts the same way but for what it adds to that environment,
/// so the environment is built once and a control that needs one more variable adds it to what this answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = (link: string, entries: string[], home: string, work: string): SpawnSyncOptions => ({ cwd: work, env: { PATH: entries.join(':'), HOME: home } });
/// ```
fn start(
    link: &Path,
    entries: &[PathBuf],
    home: &Path,
    work: &Path,
) -> Command {
    let mut texts: Vec<String> = Vec::new();
    for entry in entries {
        texts.push(entry.display().to_string());
    }
    let path_variable: String = texts.join(":");
    let mut command: Command = Command::new(link);
    command.args(PASS_THROUGH_ARGUMENTS);
    command.current_dir(work);
    command.env_clear();
    command.env("PATH", path_variable);
    command.env("HOME", home);
    return command;
}
