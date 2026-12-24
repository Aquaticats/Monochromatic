//! What:
//! Gives a Pi run's local Cargo commands a package-cache lock and a private view of the shared Cargo home,
//! while the shared Cargo home keeps downloading and unpacking under its own lock.
//! Why:
//! Every Cargo command on one machine shares `.package-cache`,
//! so a build waits behind another agent's fetch or resolution.
//! A Pi run is given a state folder of its own by the subagent driver,
//! and its local Cargo commands enter a user and mount namespace where a private tmpfs Cargo home keeps the
//! package-cache lock files and the SQLite database and journal private,
//! the shared registry and git trees are copy-on-write overlays,
//! the shared build folder is bound live,
//! and Cargo runs offline.
//! The shared home's paths stay the ones Cargo sees,
//! so the shared build folder keeps its fingerprints,
//! and the shared registry and git trees are never written by these commands.
//! The namespace keeps the propagation of the mounts it inherits,
//! so the copies of worktree clones it holds are shared peers that follow the host's unmounts (issue 6992);
//! only the mount points the private view mounts over are made private,
//! one at a time without descending into their
//! children,
//! before anything is mounted there,
//! so no mount of this namespace reaches the host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // private_build_home.ts
//! export function requested(args: string[]): boolean { /* the driver's state variable, a private verb, a Cargo.lock */ }
//! export function enter(args: string[]): number { /* unshare --user --mount --propagation unchanged */ }
//! export function runStage(args: string[], stage: string): number { /* mount tmpfs, overlays and private lock files */ }
//! ```

/// What:
/// `use std::env;` imports the process-environment module so this file can read the driver's state variable and remove
/// the re-execution marker.
/// Why:
/// The driver names the private state folder in the environment,
/// and the re-executed shadow needs to tell its two stages apart through the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { env } from 'node:process';
/// ```
use std::env;

/// What:
/// `use std::ffi::OsString;` imports `OsString`,
/// an owned operating-system string (sibling:
/// `String`,
/// the UTF-8 one).
/// Why:
/// Arguments and environment values may be arbitrary bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node passes strings to native calls and adds the NUL itself.
/// ```
use std::ffi::OsString;

/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The private view names the state folder and the shared Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses strings for paths.
/// ```
use std::path::PathBuf;

/// What:
/// `use std::process::Command;` imports the builder that starts another program.
/// Why:
/// The two namespace stages are separate programs (`unshare` and `setpriv`) started with this command builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// The variable the subagent driver gives every Pi run:
/// a folder inside the run folder where the private Cargo state lives.
/// `&str` is a borrowed text slice (sibling:
/// `String`,
/// the owned growable one) and a constant lives for the whole
/// program.
/// Why:
/// Naming the variable here keeps the driver's spelling and the shadow's spelling the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PRIVATE_STATE_VARIABLE = 'CARGO_SHADOW_PRIVATE_CARGO_STATE';
/// ```
pub const PRIVATE_STATE_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_CARGO_STATE";

/// What:
/// The variable that carries a re-executed shadow's stage through `unshare`.
/// Why:
/// `unshare` starts the executable by its own path,
/// so the re-executed binary must be told that it is still running in shadow mode and which stage to perform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REENTER_VARIABLE = 'CARGO_SHADOW_PRIVATE_NAMESPACE_STAGE';
/// ```
pub const REENTER_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_NAMESPACE_STAGE";

/// What:
/// The variable that tells `main.rs` a re-executed binary still runs in shadow mode.
/// Why:
/// The executable is named `cargo-shadow`,
/// so `main.rs` would otherwise start the command-line tool instead of the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REEXECUTED_AS_CARGO_VARIABLE = 'CARGO_SHADOW_REEXECUTED_AS_CARGO';
/// ```
pub const REEXECUTED_AS_CARGO_VARIABLE: &str = "CARGO_SHADOW_REEXECUTED_AS_CARGO";

/// What:
/// The variable that marks a process running inside a Pi run's private Cargo namespace.
/// Why:
/// Inside that namespace `.global-cache` is a private file of the run's tmpfs Cargo home,
/// so the shadow must not check or lock the shared last-use database there,
/// and the marker stays through every child command of the namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PRIVATE_NAMESPACE_ACTIVE_VARIABLE = 'CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE';
/// ```
pub const PRIVATE_NAMESPACE_ACTIVE_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE";

/// What:
/// `pub fn inside_private_namespace() -> bool` says whether this process runs inside a Pi run's private Cargo
/// namespace.
/// Why:
/// The last-use database check runs in the shadow's own process before the namespace starts,
/// and reading the private `.global-cache` inside the private Cargo home would check a file that belongs to that run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function insidePrivateNamespace(): boolean {
///   return process.env[PRIVATE_NAMESPACE_ACTIVE_VARIABLE] !== undefined;
/// }
/// ```
pub fn inside_private_namespace() -> bool {
    return env::var_os(PRIVATE_NAMESPACE_ACTIVE_VARIABLE).is_some();
}

/// What:
/// The stage that creates the namespace mounts and then starts the second stage without capabilities.
/// Why:
/// The two stages have different capabilities and one string names the only stage this implementation knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGE_MOUNT = '1';
/// ```
const STAGE_MOUNT: &str = "1";

/// What:
/// The verbs that only build,
/// test,
/// lint or read a workspace offline,
/// and so may run in the private namespace.
/// `fetch`,
/// `update`,
/// `add`,
/// `remove`,
/// `vendor`,
/// `package`,
/// `publish`,
/// `info` and the other online or registry-writing
/// verbs stay on the shared Cargo home and its lock.
/// A fixed-size array (sibling:
/// `Vec<&str>`) because the list never grows at run time.
/// Why:
/// Taking a build-like command offline on the copy-on-write view is safe only when the command does not need the network
/// or write the shared registry,
/// and those jobs keep the shared lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_VERBS = ['build', 'b', 'check', 'c', 'clippy', ...] as const;
/// ```
const PRIVATE_VERBS: [&str; 27] = [
    "build",
    "b",
    "check",
    "c",
    "clippy",
    "doc",
    "d",
    "run",
    "r",
    "test",
    "t",
    "bench",
    "fix",
    "metadata",
    "tree",
    "rustc",
    "rustdoc",
    "nextest",
    "dylint",
    "miri",
    "mutants",
    "fuzz",
    "ndk",
    "ndk-test",
    "bloat",
    "mutants-parallel",
    "mutants-gate-slot",
];

/// What:
/// `pub fn stage_from_environment() -> Option<String>` returns the stage when this process is a re-executed shadow
/// (sibling:
/// `Result<T, E>`,
/// which carries an error).
/// Why:
/// `main.rs` starts shadow mode for this variable even under the binary's own name,
/// and `run_shim` dispatches before the recursion guards run again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stageFromEnvironment(): string | undefined {
///   return process.env[REENTER_VARIABLE];
/// }
/// ```
pub fn stage_from_environment() -> Option<String> {
    return env::var(REENTER_VARIABLE).ok();
}

/// What:
/// `pub fn clear_reexecuted_marker()` removes the marker that sent this process into shadow mode before it runs real
/// Cargo.
/// Why:
/// A program Cargo starts inherits this process's environment;
/// if the marker stayed,
/// a test or script that ran the `cargo-shadow` command-line tool would be routed into shadow
/// mode instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function clearReexecutedMarker(): void {
///   delete process.env[REEXECUTED_AS_CARGO_VARIABLE];
/// }
/// ```
pub fn clear_reexecuted_marker() {
    if env::var_os(REEXECUTED_AS_CARGO_VARIABLE).is_some() {
        // What:     `unsafe { env::remove_var(..) }` deletes a process environment variable.
        // Why:      The marker must not reach real Cargo or its children.
        // Gotcha:   Rust marks changing the environment unsafe because another thread may be reading it; this process is
        //           single-threaded here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // delete process.env[name];
        // ```
        unsafe {
            env::remove_var(REEXECUTED_AS_CARGO_VARIABLE);
        }
    }
}

/// What:
/// `pub fn requested(arguments: &[OsString]) -> bool` says whether this command should enter the private namespace.
/// Why:
/// The driver gives every Pi run a private state folder and the shadow decides whether the command is safe to take
/// offline on a copy-on-write view of the shared Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function requested(args: string[]): boolean {
///   return Boolean(stateFolder()) && PRIVATE_VERBS.includes(verb(args)) && hasLockfile(workspaceRoot(args));
/// }
/// ```
pub fn requested(arguments: &[OsString]) -> bool {
    let state: Option<OsString> = env::var_os(PRIVATE_STATE_VARIABLE);
    // `let Some(..) else`: binds the present value or takes the early-return branch.
    let Some(state_folder) = state else {
        return false;
    };
    if state_folder.is_empty() {
        return false;
    }
    // `let Some(..) else`: no verb means Cargo prints help, which is not a build-like command.
    let Some(verb) = crate::verb::find_verb(arguments) else {
        return false;
    };
    if !PRIVATE_VERBS.contains(&verb.as_str()) {
        return false;
    }
    // The classification already recognizes --no-deps before the option terminator.
    // That metadata query opens neither package cache, so it needs no private home.
    if verb == "metadata"
        && matches!(
            crate::verb::treatment_of(arguments),
            crate::verb::Treatment::PassThrough
        )
    {
        return false;
    }
    // `Vec<String>` is an owned growable list (sibling: `&[String]`), holding the arguments as text before `--`.
    let words: Vec<String> = crate::verb::words_before_double_dash(arguments);
    for word in &words {
        // `&word` lends the string to the containment check.
        if crate::verb::HELP_OR_VERSION_WORDS.contains(&word.as_str()) {
            return false;
        }
    }
    if verb == crate::verb::HELP_VERB {
        return false;
    }
    return workspace_root_of(arguments).is_some();
}

/// What:
/// `fn workspace_root_of(arguments: &[OsString]) -> Option<PathBuf>` names the Cargo workspace root the command works
/// in when that root holds a `Cargo.lock`.
/// Why:
/// Both the decision to enter the namespace and the choice of which worktree mount to keep ask the same question,
/// and a workspace without a lockfile has no Cargo resolution that could wait on the package-cache lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceRootOf(args: string[]): string | undefined {
///   const root = findCargoRoot(startDir(args, process.cwd()));
///   return root && existsSync(join(root, 'Cargo.lock')) ? root : undefined;
/// }
/// ```
fn workspace_root_of(arguments: &[OsString]) -> Option<PathBuf> {
    let current: PathBuf = match env::current_dir() {
        Ok(found) => found,
        Err(_) => return None,
    };
    let start: PathBuf = crate::shadow_step::start_dir(arguments, &current);
    let root: PathBuf = crate::workspace::find_cargo_root(&start)?;
    if !root.join(crate::constants::LOCKFILE_NAME).is_file() {
        return None;
    }
    return Some(root);
}

/// What:
/// `pub fn enter(arguments: &[OsString]) -> i32` re-executes this binary under `unshare` in a private namespace and
/// returns its status.
/// Why:
/// The namespace belongs to the whole Cargo command and its children,
/// so the re-execution wraps the shadow before the install step and the real Cargo start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function enter(args: string[]): number {
///   return spawnSync('unshare', ['--user', '--map-current-user', '--keep-caps', '--mount', '--propagation', 'unchanged', '--', exe, ...args]).status;
/// }
/// ```
pub fn enter(arguments: &[OsString]) -> i32 {
    let executable: PathBuf = match env::current_exe() {
        Ok(found) => found,
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not find its own executable for a private Cargo namespace: {error}"
            );
            return 1;
        }
    };
    // `Command::new` builds a program to start; `mut` lets the options below be added to the same command.
    let mut command: Command = Command::new("unshare");
    command.args([
        "--user",
        "--map-current-user",
        "--keep-caps",
        "--mount",
        "--propagation",
        "unchanged",
        "--",
    ]);
    command.arg(&executable);
    command.args(arguments);
    command.env(REENTER_VARIABLE, STAGE_MOUNT);
    command.env(REEXECUTED_AS_CARGO_VARIABLE, "1");
    match command.status() {
        Ok(status) => return crate::shim::exit_code_of(status),
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not start unshare to give this command a private Cargo namespace: {error}"
            );
            return 1;
        }
    }
}

/// What:
/// `pub fn run_stage(arguments: &[OsString], stage: &str) -> i32` runs the stage named by `stage`.
/// Why:
/// Stage one mounts the private view and starts stage two without capabilities;
/// stage two runs the ordinary shadow without repeating the recursion guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runStage(args: string[], stage: string): number {
///   mountPrivateView();
///   return startInsideWithoutCapabilities(args);
/// }
/// ```
pub fn run_stage(
    arguments: &[OsString],
    stage: &str,
) -> i32 {
    if stage != STAGE_MOUNT {
        eprintln!(
            "cargo-shadow: a private Cargo namespace was started with an unknown stage `{stage}`"
        );
        return 1;
    }
    match mount_private_view() {
        Ok(()) => {}
        Err(message) => {
            eprintln!("cargo-shadow: {message}");
            return 1;
        }
    }
    return start_inside_without_capabilities(arguments);
}

/// What:
/// `fn start_inside_without_capabilities(arguments: &[OsString]) -> i32` starts this binary under `setpriv` with no
/// capabilities,
/// keeping the namespace's mount view.
/// Why:
/// The mounts need the capabilities of the new user namespace;
/// Cargo and the programs it starts are ordinary processes of this account and should see no capabilities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startInsideWithoutCapabilities(args: string[]): number {
///   return spawnSync('setpriv', ['--inh-caps=-all', '--', exe, ...args]).status;
/// }
/// ```
fn start_inside_without_capabilities(arguments: &[OsString]) -> i32 {
    let executable: PathBuf = match env::current_exe() {
        Ok(found) => found,
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not find its own executable for a private Cargo namespace: {error}"
            );
            return 1;
        }
    };
    // `libc::geteuid` returns the numeric effective user id; `.to_string()` makes it text for the argument list.
    let uid: String = unsafe { libc::geteuid() }.to_string();
    // `libc::getegid` returns the numeric effective group id; `.to_string()` makes it text for the argument list.
    let gid: String = unsafe { libc::getegid() }.to_string();
    let mut command: Command = Command::new("setpriv");
    command.args([
        "--reuid",
        &uid,
        "--regid",
        &gid,
        "--keep-groups",
        "--inh-caps=-all",
        "--ambient-caps=-all",
        "--bounding-set=-all",
        "--",
    ]);
    command.arg(&executable);
    command.args(arguments);
    // The outer process already checked the recursion guards. The second stage must not see the driver's request and
    // enter another namespace, and a child cargo command (for example a test's fixture) sees none of these markers.
    command.env_remove(PRIVATE_STATE_VARIABLE);
    command.env_remove(REENTER_VARIABLE);
    command.env_remove(crate::guard::GUARD_VARIABLE);
    command.env_remove(crate::shadow_identity::ARRIVAL_VARIABLE);
    command.env(REEXECUTED_AS_CARGO_VARIABLE, "1");
    // This marker stays for the whole namespace, including nested cargo commands, so none of them reads the private
    // `.global-cache` (`global_cache_repair.rs`).
    command.env(PRIVATE_NAMESPACE_ACTIVE_VARIABLE, "1");
    command.env("CARGO_NET_OFFLINE", "true");
    match command.status() {
        Ok(status) => return crate::shim::exit_code_of(status),
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not drop the private namespace's capabilities with setpriv: {error}"
            );
            return 1;
        }
    }
}

/// Builds the namespace's private Cargo home view.
use crate::private_build_home_mount_calls::mount_private_view;

/// What:
/// `pub(crate) fn verb_is_private(verb: &str) -> bool` says whether one command word is safe in the private view.
/// Why:
/// The unit tests check the fixed list without starting `unshare`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function verbIsPrivate(verb: string): boolean {
///   return PRIVATE_VERBS.includes(verb);
/// }
/// ```
#[cfg(test)]
pub(crate) fn verb_is_private(verb: &str) -> bool {
    return PRIVATE_VERBS.contains(&verb);
}

/// What:
/// The unit tests of the private Cargo view's verb list and mount selection.
/// Why:
/// The list decides which commands enter `unshare` and run offline,
/// and the mount selection decides which worktree clones a build holds.
#[cfg(test)]
#[path = "private_build_home_tests.rs"]
mod private_build_home_tests;
