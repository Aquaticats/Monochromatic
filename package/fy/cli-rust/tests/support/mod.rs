//! What:
//!     Fixtures and helpers shared by the rust-cli-fy integration tests.
//! Why:
//!     Every real call needs a disposable crate with a lockfile and a way to start the built command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function makeStandaloneCrate(...): TempDir;
//! export function runTool(cwd: string, args: string[]): SpawnSyncReturns<string>;
//! ```
#![allow(dead_code)] // Each test binary includes this module whole and uses the part it needs.

/// What:
///     `fs` writes fixture manifests and sources and creates fixture folders.
/// Why:
///     Each test writes its own crates and leaves no fixture behind on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `CommandExt` adds `process_group` to `Command` on Unix.
/// Why:
///     The timeout helper puts the tool and its generated program in one group to kill together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn with detached process group and kill the group.
/// ```
#[cfg(unix)]
use std::os::unix::process::CommandExt as _;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture paths are passed to the tool and joined with file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Command` starts the built tool or Cargo,
///     and `Output` holds the captured stdout,
///     stderr and status.
/// Why:
///     The tests are real invocations of the built command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
///     `thread` sleeps between deadline polls of a spawned tool process.
/// Why:
///     A bounded timeout test must wait without an unbounded blocking `wait`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Atomics.wait or a Promise delay around a timed child process.
/// ```
use std::thread;
/// What:
///     `Duration` and `Instant` bound a spawned tool process with a deadline.
/// Why:
///     A missing wake must fail the test instead of hanging forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// What:
///     `TempDir` and `Builder` create a temporary folder with a chosen prefix.
///     Its sibling `TempDir::new` chooses no prefix,
///     so a leak is harder to identify.
/// Why:
///     Fixture folders live under Cargo's test temporary directory and are removed on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     The path Cargo gives the test binary of this crate for the freshly built `rust-cli-fy` program.
/// Why:
///     It names the binary of this build,
///     whatever the profile and platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_rust_cli_fy!;
/// ```
pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_rust-cli-fy");
/// What:
///     The exit status a successful program returns.
/// Why:
///     Tests state the exact expected status instead of only checking success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUCCESS_STATUS = 0;
/// ```
pub(crate) const SUCCESS_STATUS: i32 = 0;
/// What:
///     The exit status a tool or returned error uses.
/// Why:
///     Returned `Err` and tool failures must end with this exact status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_STATUS = 1;
/// ```
pub(crate) const FAILURE_STATUS: i32 = 1;

/// What:
///     Creates a disposable folder under Cargo's test temporary directory.
/// Why:
///     Every fixture gets a folder of its own that is removed even when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(label: string): TempDir {
///   return mkdtempSync(join(CARGO_TARGET_TMPDIR, `rust-cli-fy-${label}-`));
/// }
/// ```
pub(crate) fn fixture_folder(label: &str) -> TempDir {
    let prefix: String = format!("rust-cli-fy-{label}-");
    // `tempdir_in` makes the folder under Cargo's test build directory and deletes it on drop.
    return Builder::new()
        .prefix(&prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("make the fixture folder");
}

/// What:
///     Writes a standalone library crate's manifest and source and generates its Cargo.lock.
/// Why:
///     The tests need real Cargo packages whose package or library names can differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeStandaloneCrate(label: string, packageName: string, libName: string | undefined, source: string): TempDir
/// ```
pub(crate) fn make_standalone_crate(
    label: &str,
    package_name: &str,
    library_name: Option<&str>,
    source: &str,
) -> TempDir {
    let folder: TempDir = fixture_folder(label);
    // Create the crate in the disposable fixture folder.
    make_standalone_crate_at(folder.path(), package_name, library_name, source);
    return folder;
}

/// What:
///     Writes a standalone library crate's manifest and source at a chosen folder and generates its lock.
/// Why:
///     Controls for unusual folder names and crate config need a chosen crate directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeStandaloneCrateAt(folder: string, packageName: string, libName: string | undefined, source: string): string
/// ```
pub(crate) fn make_standalone_crate_at(
    folder: &Path,
    package_name: &str,
    library_name: Option<&str>,
    source: &str,
) -> PathBuf {
    fs::create_dir_all(folder).expect("create the fixture crate folder");
    let library_section: String = match library_name {
        Some(name) => format!("\n[lib]\nname = \"{name}\"\n"),
        None => String::new(),
    };
    let manifest: String = format!(
        "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n{library_section}"
    );
    let manifest_path: PathBuf = folder.join("Cargo.toml");
    fs::write(&manifest_path, manifest).expect("write the fixture Cargo.toml");
    fs::create_dir_all(folder.join("src")).expect("create the fixture src folder");
    fs::write(folder.join("src/lib.rs"), source).expect("write the fixture library source");
    generate_lockfile(&manifest_path);
    return manifest_path;
}

/// What:
///     Writes a standalone library crate with extra manifest sections such as `[dependencies]` and generates its lock.
/// Why:
///     Async controls need a fixture that declares Tokio for its library,
///     and a crate whose Tokio dependency is only a dev or build dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeStandaloneCrateWithDependencies(label: string, packageName: string, source: string, extraManifest: string): TempDir
/// ```
pub(crate) fn make_standalone_crate_with_dependencies(
    label: &str,
    package_name: &str,
    source: &str,
    extra_manifest: &str,
) -> TempDir {
    let folder: TempDir = fixture_folder(label);
    write_standalone_crate_with_dependencies_at(
        folder.path(),
        package_name,
        source,
        extra_manifest,
    );
    return folder;
}

/// What:
///     Writes a standalone library crate with extra manifest sections at a chosen folder and generates its lock.
/// Why:
///     Transitive and path-Tokio fixtures need sibling crates in one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandaloneCrateWithDependenciesAt(folder: string, packageName: string, source: string, extraManifest: string): void
/// ```
fn write_standalone_crate_with_dependencies_at(
    folder: &Path,
    package_name: &str,
    source: &str,
    extra_manifest: &str,
) {
    fs::create_dir_all(folder).expect("create the fixture crate folder");
    let manifest: String = format!(
        "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n{extra_manifest}"
    );
    let manifest_path: PathBuf = folder.join("Cargo.toml");
    fs::write(&manifest_path, manifest).expect("write the fixture Cargo.toml");
    fs::create_dir_all(folder.join("src")).expect("create the fixture src folder");
    fs::write(folder.join("src/lib.rs"), source).expect("write the fixture library source");
    generate_lockfile(&manifest_path);
}

/// What:
///     Writes a library crate from complete manifest text at a chosen folder and generates its Cargo.lock.
/// Why:
///     Transitive and path-Tokio fixtures need sibling crates with exact manifests,
///     and a sibling without its own `[workspace]` table would be read as a member of this package's workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCrateAt(folder: string, manifest: string, source: string): string
/// ```
pub(crate) fn write_crate_at(
    folder: &Path,
    manifest: &str,
    source: &str,
) -> PathBuf {
    fs::create_dir_all(folder).expect("create the fixture crate folder");
    let manifest_path: PathBuf = folder.join("Cargo.toml");
    let manifest_text: String = if manifest.contains("[workspace]") {
        manifest.to_owned()
    } else {
        format!("{manifest}\n[workspace]\n")
    };
    fs::write(&manifest_path, manifest_text).expect("write the fixture Cargo.toml");
    fs::create_dir_all(folder.join("src")).expect("create the fixture src folder");
    fs::write(folder.join("src/lib.rs"), source).expect("write the fixture library source");
    generate_lockfile(&manifest_path);
    return manifest_path;
}

/// What:
///     Writes a fixture crate with only a binary target and its Cargo.lock.
/// Why:
///     The tool must refuse a package whose library target is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeBinaryOnlyCrate(label: string): TempDir
/// ```
pub(crate) fn make_binary_only_crate(label: &str) -> TempDir {
    let folder: TempDir = fixture_folder(label);
    let manifest: String = String::from(
        "[package]\nname = \"binary-only\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    );
    fs::write(folder.path().join("Cargo.toml"), manifest).expect("write the fixture Cargo.toml");
    fs::create_dir_all(folder.path().join("src")).expect("create the fixture src folder");
    fs::write(folder.path().join("src/main.rs"), "fn main() {}\n")
        .expect("write the fixture binary source");
    generate_lockfile(&folder.path().join("Cargo.toml"));
    return folder;
}

/// What:
///     Writes a fixture workspace with one member library crate and generates its root Cargo.lock.
/// Why:
///     A bare package name is found only through Cargo metadata of the current workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorkspaceWithMember(label: string, packageName: string, source: string): TempDir
/// ```
pub(crate) fn make_workspace_with_member(
    label: &str,
    package_name: &str,
    source: &str,
) -> TempDir {
    return make_workspace_with_members(label, &[(package_name, source)]);
}

/// What:
///     Writes a fixture workspace with named member library crates and generates its root Cargo.lock.
/// Why:
///     Controls for workspace lookup,
///     unique member binaries and concurrent member calls need several members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorkspaceWithMembers(label: string, members: [name: string, source: string][]): TempDir
/// ```
pub(crate) fn make_workspace_with_members(
    label: &str,
    members: &[(&str, &str)],
) -> TempDir {
    let folder: TempDir = fixture_folder(label);
    let mut member_names: Vec<String> = Vec::new();
    for (name, _) in members {
        member_names.push(format!("\"{name}\""));
    }
    let workspace_manifest: String = format!(
        "[workspace]\nmembers = [{}]\nresolver = \"3\"\n",
        member_names.join(", ")
    );
    fs::write(folder.path().join("Cargo.toml"), workspace_manifest)
        .expect("write the workspace Cargo.toml");
    // The fixture workspace is its own repository root so a miss never searches the real repository's manifests.
    fs::write(
        folder.path().join("pnpm-workspace.yaml"),
        "packages:\n  - package/*\n",
    )
    .expect("write the fixture pnpm-workspace.yaml marker");
    for (package_name, source) in members {
        let member_folder: PathBuf = folder.path().join(package_name);
        fs::create_dir_all(member_folder.join("src")).expect("create the member src folder");
        let member_manifest: String = format!(
            "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
        );
        fs::write(member_folder.join("Cargo.toml"), member_manifest)
            .expect("write the member Cargo.toml");
        fs::write(member_folder.join("src/lib.rs"), source)
            .expect("write the member library source");
    }
    generate_lockfile(&folder.path().join("Cargo.toml"));
    return folder;
}

/// What:
///     Makes a disposable repository root carrying the `pnpm-workspace.yaml` marker this tool searches for.
/// Why:
///     Repository name-search controls need a root that stops the walk inside Cargo's test directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeRepositoryRoot(label: string): TempDir {
///   const folder = fixtureFolder(label);
///   writeFileSync(join(folder.path, 'pnpm-workspace.yaml'), 'packages:\n  - package/*\n');
///   return folder;
/// }
/// ```
pub(crate) fn make_repository_root(label: &str) -> TempDir {
    let folder: TempDir = fixture_folder(label);
    // The marker matches the workspace file the repository's root-discovery tools accept.
    fs::write(
        folder.path().join("pnpm-workspace.yaml"),
        "packages:\n  - package/*\n",
    )
    .expect("write the fixture pnpm-workspace.yaml marker");
    return folder;
}

/// What:
///     Adds one library crate at the repository's fixed `package/<category>/<folder>` depth.
/// Why:
///     The repository search looks exactly two folders below `package/` by manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addRepositoryPackage(repo: string, category: string, folder: string, packageName: string, source: string): string {
///   return makeStandaloneCrateAt(join(repo, 'package', category, folder), packageName, undefined, source);
/// }
/// ```
pub(crate) fn add_repository_package(
    repository: &Path,
    category: &str,
    folder: &str,
    package_name: &str,
    source: &str,
) -> PathBuf {
    let crate_folder: PathBuf = repository.join("package").join(category).join(folder);
    return make_standalone_crate_at(&crate_folder, package_name, None, source);
}

/// What:
///     Runs `cargo generate-lockfile --offline` on a fixture manifest.
/// Why:
///     The tool copies the called crate's Cargo.lock,
///     so every fixture crate needs one Cargo really wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generateLockfile(manifest: string): void {
///   spawnSync('cargo', ['generate-lockfile', '--offline', '--manifest-path', manifest], { env: { ...process.env, CARGO_NET_OFFLINE: 'true' } });
/// }
/// ```
pub(crate) fn generate_lockfile(manifest: &Path) {
    // `output` captures Cargo's messages so a fixture failure reports them in the panic.
    let output: Output = Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(manifest)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("start cargo generate-lockfile for the fixture");
    assert!(
        output.status.success(),
        "cargo generate-lockfile failed for {}: {}",
        manifest.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
///     Starts the built `rust-cli-fy` command in a chosen working folder.
/// Why:
///     Path lookup and workspace package lookup depend on the working folder,
///     and the tests read the command's real streams and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTool(cwd: string, args: string[]): Output {
///   return spawnSync(BIN, args, { cwd, env: { ...process.env, CARGO_NET_OFFLINE: 'true' }, encoding: 'utf8' });
/// }
/// ```
pub(crate) fn run_tool(
    cwd: &Path,
    arguments: &[&str],
) -> Output {
    return run_tool_with_environment(cwd, arguments, &[]);
}

/// What:
///     `TimedOutRun` carries the timed-out process group id and its generated programs before the kill.
/// Why:
///     The timeout control asserts a generated program was running before it checks that the kill removed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedOutRun = { groupId: number; runningGeneratedPrograms: number[] };
/// ```
pub(crate) struct TimedOutRun {
    /// Process group id equal to the tool child pid.
    pub(crate) group_id: u32,
    /// Generated program pids observed just before the group kill.
    pub(crate) running_generated_programs: Vec<u32>,
}

/// What:
///     `clear_inherited_target_directory` removes `CARGO_TARGET_DIR` from one child command's environment.
/// Why:
///     Each fixture crate keeps its generated entry and binary under its own `target` folder,
///     and an inherited target folder would move them somewhere the test's assertions do not look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearInheritedTargetDirectory(command: ChildProcess): void {
///   delete command.env.CARGO_TARGET_DIR;
/// }
/// ```
pub(crate) fn clear_inherited_target_directory(command: &mut Command) {
    // What:     `&mut Command` is a mutable borrow (a borrowed value the callee may change, sibling: `&Command` read-only); `.env_remove` removes one variable from the child's environment.
    // Why:      The fixture's own target folder is what the assertions name,
    //           so a target directory inherited from the test runner must not reach the tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env.CARGO_TARGET_DIR = undefined;
    // ```
    command.env_remove("CARGO_TARGET_DIR");
}

/// What:
///     Finds generated call processes that belong to one process group.
/// Why:
///     Matching the group id finds a generated program wherever its crate keeps its target folder,
///     and the long `args` column keeps a runner's deep checkout path from truncating the program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedProgramsInGroup(groupId: number): number[] {
///   const output = execFileSync('ps', ['-ww', '-eo', 'pid=,pgid=,args='], { encoding: 'utf8' });
///   if (output.status !== 0) throw new Error(output.stderr);
///   return output.stdout.split('\n').filter(line => Number(line.split(/\s+/)[1]) === groupId && line.includes('rust_cli_fy_call_'))
///     .map(line => Number(line.split(/\s+/)[0]));
/// }
/// ```
pub(crate) fn generated_programs_in_group(group_id: u32) -> Result<Vec<u32>, String> {
    // What:     `match Command::...output()` chooses between the started program's answer and a start failure; `Ok(output)` wraps a success and `Err(error)` a failure.
    // Why:      A runner that cannot start `ps` or refuses the listing leaves the caller a plain reason to print,
    //           rather than a panic or an empty list read as "no survivors".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output;
    // try { output = execFileSync('ps', ['-ww', '-eo', 'pid=,pgid=,args=']); }
    // catch (error) { throw new Error(`cannot run ps: ${error}`); }
    // if (output.status !== 0) throw new Error(`ps exited with ${output.status}: ${output.stderr}`);
    // ```
    let output: Output = match Command::new("ps")
        .args(["-ww", "-eo", "pid=,pgid=,args="])
        .output()
    {
        Ok(output) => output,
        Err(error) => return Err(format!("cannot run ps: {error}")),
    };
    if !output.status.success() {
        // What:     `!output.status.success()` is true when `ps` ended nonzero; `format!` builds an owned `String`.
        // Why:      A refused listing must carry `ps`'s own reason so the test can skip with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (status !== 0) throw new Error(`ps exited with ${status}: ${stderr}`);
        // ```
        return Err(format!(
            "ps exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    // `text` is the process table as text.
    let text: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `pids` collects matching generated-program process ids.
    let mut pids: Vec<u32> = Vec::new();
    for line in text.lines() {
        // `fields` reads pid,
        // pgid and the remaining command arguments.
        let fields: [&str; 2] = match line
            .split_whitespace()
            .take(2)
            .collect::<Vec<&str>>()
            .as_slice()
        {
            [pid_text, pgid_text] => [*pid_text, *pgid_text],
            _ => continue,
        };
        // `pgid` reads the second process table column.
        let pgid: u32 = match fields[1].parse() {
            Ok(pgid) => pgid,
            Err(_) => continue,
        };
        if pgid != group_id || !line.contains("rust_cli_fy_call_") {
            continue;
        }
        // `pid` reads the leading numeric process id.
        let pid: u32 = match fields[0].parse() {
            Ok(pid) => pid,
            Err(_) => continue,
        };
        if pid != std::process::id() {
            pids.push(pid);
        }
    }
    // What:     `Ok(pids)` wraps the collected process ids as the successful answer of `Result` (siblings: `Option`, which has no error value).
    // Why:      The caller can tell a completed listing with no survivor from a listing that could not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pids;
    // ```
    return Ok(pids);
}

/// What:
///     Starts the built `rust-cli-fy` command in its own process group and reports the timed-out group.
/// Why:
///     The timeout control checks survivors by process group instead of by target-directory arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runToolWithTimeoutGroup(cwd: string, args: string[], timeoutMs: number): Output | TimedOutRun {
///   const child = spawn(BIN, args, { cwd, env: { ...process.env, CARGO_NET_OFFLINE: 'true' } });
///   child.processGroupId = child.pid;
///   if (timedOut) { const running = generatedProgramsInGroup(child.pid); killGroup(child.pid); return { groupId: child.pid, runningGeneratedPrograms: running }; }
///   return captureOutput(child);
/// }
/// ```
pub(crate) fn run_tool_with_timeout_group(
    cwd: &Path,
    arguments: &[&str],
    timeout: Duration,
) -> Result<Output, TimedOutRun> {
    // `command` starts the built tool with piped streams so its output is read after it ends.
    let mut command: Command = Command::new(BIN);
    command
        .current_dir(cwd)
        .args(arguments)
        .env("CARGO_NET_OFFLINE", "true")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What: remove an inherited target folder so the fixture keeps its own.
    // Why: the generated entry and binary are looked up under the fixture's own `target` folder.
    clear_inherited_target_directory(&mut command);
    // `process_group(0)` puts the tool and the generated program it starts in one killable process group.
    #[cfg(unix)]
    {
        command.process_group(0);
    }
    // `child` is the started tool process whose exit is bounded by the deadline.
    let mut child = command
        .spawn()
        .expect("start the built rust-cli-fy program");
    // `group_id` equals the child pid because `process_group(0)` started its own group.
    let group_id: u32 = child.id();
    // `deadline` is the instant after which the tool is killed and the timeout reported.
    let deadline: Instant = Instant::now() + timeout;
    loop {
        // `try_wait` returns the status once the process exits without blocking.
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(error) => panic!("cannot check the built rust-cli-fy program: {error}"),
        }
        if Instant::now() >= deadline {
            // `running_generated_programs` records the generated programs running before the kill.
            let running_generated_programs: Vec<u32> = match generated_programs_in_group(group_id) {
                Ok(programs) => programs,
                Err(reason) => {
                    // What: `eprintln!` writes one line to standard error; the empty list means this run observed none.
                    // Why:  A host without `ps` still kills the process group, and the reason is visible in the test log.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.error(`cannot list the timed-out process group: ${reason}`);
                    // programs = [];
                    // ```
                    eprintln!("cannot list the timed-out process group: {reason}");
                    Vec::new()
                }
            };
            // `kill -s KILL -- -PGID` stops the tool and every child such as a hung generated program.
            #[cfg(unix)]
            {
                // `group` is the negative process group id equal to the tool child pid.
                let group: String = format!("-{}", child.id());
                let _ = Command::new("kill")
                    .args(["-s", "KILL", "--", group.as_str()])
                    .status();
            }
            let _ = child.kill();
            let _ = child.wait();
            // `Err(...)` reports the timed-out group and the programs observed before the kill.
            return Err(TimedOutRun {
                group_id,
                running_generated_programs,
            });
        }
        thread::sleep(Duration::from_millis(5));
    }
    // `wait_with_output` collects the exited process's captured streams and status.
    return Ok(child
        .wait_with_output()
        .expect("collect the built rust-cli-fy program output"));
}

/// What:
///     Starts the built `rust-cli-fy` command and fails the test if it runs past a deadline.
/// Why:
///     A lost wake in the standard executor must fail with a timeout instead of hanging forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runToolWithTimeout(cwd: string, args: string[], timeoutMs: number): Output {
///   const child = spawn(BIN, args, { cwd, env: { ...process.env, CARGO_NET_OFFLINE: 'true' } });
///   while (!exited && Date.now() < deadline) wait(5);
///   if (!exited) { child.kill(); throw new Error('timeout'); }
///   return captureOutput(child);
/// }
/// ```
pub(crate) fn run_tool_with_timeout(
    cwd: &Path,
    arguments: &[&str],
    timeout: Duration,
) -> Output {
    // `outcome` returns the captured output or the timed-out process group id.
    let outcome = run_tool_with_timeout_group(cwd, arguments, timeout);
    return match outcome {
        Ok(output) => output,
        Err(_timed_out) => panic!(
            "the built rust-cli-fy program did not finish within {} ms",
            timeout.as_millis()
        ),
    };
}

/// What:
///     Starts the built `rust-cli-fy` command with extra environment variables.
/// Why:
///     Controls for forced Cargo colour and custom tool search paths need to change one variable without changing others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runToolWithEnvironment(cwd: string, args: string[], envs: [string, string][]): Output {
///   return spawnSync(BIN, args, { cwd, env: { ...process.env, CARGO_NET_OFFLINE: 'true', ...Object.fromEntries(envs) }, encoding: 'utf8' });
/// }
/// ```
pub(crate) fn run_tool_with_environment(
    cwd: &Path,
    arguments: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    // `command` is built once so each extra variable overrides the inherited process value.
    let mut command: Command = Command::new(BIN);
    command
        .current_dir(cwd)
        .args(arguments)
        .env("CARGO_NET_OFFLINE", "true");
    // What: remove an inherited target folder before the caller's own overrides apply.
    // Why: the fixture's assertions look under its own `target` folder.
    clear_inherited_target_directory(&mut command);
    for (name, value) in environment {
        command.env(name, value);
    }
    return command
        .output()
        .expect("start the built rust-cli-fy program");
}

/// What:
///     The repository root above this package.
/// Why:
///     The fs-id call example runs from the repository root with a relative manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPO_ROOT = resolve(__dirname, '../../../..');
/// ```
pub(crate) fn repo_root() -> PathBuf {
    // `ancestors` walks from the crate folder up; three steps reach package/fy/cli-rust's repository root.
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the package sits three folders below the repository root")
        .to_path_buf();
}
