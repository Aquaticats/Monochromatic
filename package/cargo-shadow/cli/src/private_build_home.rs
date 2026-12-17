//! What:
//! Gives a Pi run's local Cargo commands a package-cache lock and a private view of the shared Cargo home,
//! while the shared Cargo home keeps downloading and unpacking under its own lock.
//! Why:
//! Every Cargo command on one machine shares `.package-cache`,
//! so a build waits behind another agent's fetch or resolution.
//! A Pi run is given a state folder of its own by the subagent driver,
//! and its local Cargo commands enter a user and mount namespace where the package-cache lock files are private,
//! the shared registry and git trees are copy-on-write overlays,
//! and Cargo runs offline.
//! The shared home's paths stay the ones Cargo sees,
//! so the shared build folder keeps its fingerprints,
//! and the shared registry and git trees are never written by these commands.
//! The namespace also detaches every other worktree's clone mount it inherited,
//! so a build holds a copy of no worktree but the one it works in and a finished other worktree's removal is not blocked
//! until the build ends (issue 6992);
//! a host unmount does not reach a namespace whose mounts are private.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // private_build_home.ts
//! export function requested(args: string[]): boolean { /* the driver's state variable, a private verb, a Cargo.lock */ }
//! export function enter(args: string[]): number { /* unshare --user --mount --propagation private */ }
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
/// `use std::ffi::{CString, OsString};` imports `CString`, a byte string with a terminating NUL that the kernel calls
/// take, and `OsString`, an owned operating-system string (sibling: `String`, the UTF-8 one).
/// Why:
/// Mount paths reach the kernel as C strings,
/// and arguments and environment values may be arbitrary bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node passes strings to native calls and adds the NUL itself.
/// ```
use std::ffi::{
    CString,
    OsString,
};

/// What:
/// `use std::fs;` imports the file-system module for creating the private state files and reading the mount table.
/// Why:
/// The namespace's state folders are made here,
/// and the list of inherited mounts comes from `/proc/self/mountinfo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, openSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::os::unix::ffi::{OsStrExt, OsStringExt};` imports the Unix traits that lend or build operating-system strings
/// from raw bytes.
/// Why:
/// Paths are converted to the bytes a C string needs without assuming they are UTF-8,
/// and a mount point read with octal escapes is rebuilt as the exact bytes the kernel named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node uses Buffers for byte-exact paths.
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The private view names the state folder, the shared Cargo home and each mount target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses strings for paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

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
/// `&str` is a borrowed text slice (sibling: `String`, the owned growable one) and a constant lives for the whole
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
/// The verbs that only build, test, lint or read a workspace offline,
/// and so may run in the private namespace.
/// `fetch`, `update`, `add`, `remove`, `vendor`, `package`, `publish`, `info` and the other online or registry-writing
/// verbs stay on the shared Cargo home and its lock.
/// A fixed-size array (sibling: `Vec<&str>`) because the list never grows at run time.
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
/// (sibling: `Result<T, E>`, which carries an error).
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
/// if the marker stayed, a test or script that ran the `cargo-shadow` command-line tool would be routed into shadow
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
///   return spawnSync('unshare', ['--user', '--map-current-user', '--keep-caps', '--mount', '--propagation', 'private', '--', exe, ...args]).status;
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
        "private",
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
    match detach_other_worktree_mounts(arguments) {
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
/// capabilities, keeping the namespace's mount view.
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

/// What:
/// `fn shared_cargo_home() -> Result<PathBuf, String>` names the Cargo home this command's environment uses.
/// Why:
/// The private namespace overlays and mounts inside that home so Cargo's paths and build fingerprints stay the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedCargoHome(): string {
///   return process.env.CARGO_HOME || join(process.env.HOME, '.cargo');
/// }
/// ```
fn shared_cargo_home() -> Result<PathBuf, String> {
    if let Some(home) = env::var_os("CARGO_HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home));
    }
    match env::var_os("HOME") {
        Some(home) if !home.is_empty() => return Ok(PathBuf::from(home).join(".cargo")),
        _ => {
            return Err(String::from(
                "neither CARGO_HOME nor HOME names a Cargo home",
            ));
        }
    }
}

/// What:
/// `fn path_c_string(path: &Path) -> Result<CString, String>` converts a path to the bytes the kernel takes.
/// Why:
/// Every mount call needs a NUL-terminated path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathCString(path: string): Buffer { return Buffer.from(path + '\0'); }
/// ```
fn path_c_string(path: &Path) -> Result<CString, String> {
    // `as_bytes` lends the path's bytes; `CString::new` copies them with a trailing NUL.
    return CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        return format!(
            "a path for a private Cargo mount holds a NUL byte: {}",
            path.display()
        );
    });
}

/// What:
/// `fn mount_call(source, target, filesystem, flags, data) -> Result<(), String>` makes one mount syscall and names a
/// failure with its operands.
/// Why:
/// The private view is made of tmpfs, overlay and bind mounts,
/// and a failure must say which mount failed without hiding the kernel's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountCall(source: string, target: string, filesystem: string, flags: number, data: string): void { /* syscall */ }
/// ```
fn mount_call(
    source: &str,
    target: &Path,
    filesystem: &str,
    flags: libc::c_ulong,
    data: &str,
) -> Result<(), String> {
    // `CString::new` copies the source text with the NUL the kernel expects.
    let source_c: CString = CString::new(source).map_err(|_| {
        return format!("a mount source for a private Cargo namespace holds a NUL byte: {source}");
    })?;
    // The filesystem name is "tmpfs" or "overlay" here; the NUL check keeps the same shape as the others.
    let filesystem_c: CString = CString::new(filesystem).map_err(|_| {
        return format!(
            "a mount filesystem for a private Cargo namespace holds a NUL byte: {filesystem}"
        );
    })?;
    // The data is the tmpfs mode or the overlay's lower, upper and work folder lists.
    let data_c: CString = CString::new(data).map_err(|_| {
        return format!("mount data for a private Cargo namespace holds a NUL byte: {data}");
    })?;
    let target_c: CString = path_c_string(target)?;
    // What:     `unsafe { libc::mount(..) }` makes the raw mount system call.
    // Why:      The standard library has no mount wrapper, and the kernel is the only one that can create the private
    //           view.
    // Gotcha:   The pointers must stay valid for the call; the CString bindings above own them until it returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node has no bindings for mount(2).
    // ```
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            filesystem_c.as_ptr(),
            flags,
            data_c.as_ptr().cast(),
        )
    };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not mount {filesystem} from {source} at {}: {}",
        target.display(),
        std::io::Error::last_os_error()
    ));
}

/// What:
/// `fn mount_bind(source: &Path, target: &Path) -> Result<(), String>` binds one file or folder over another.
/// Why:
/// The lock files and the shared paths are mounted with one bind call each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountBind(source: string, target: string): void { /* mount(source, target, null, MS_BIND, null) */ }
/// ```
fn mount_bind(
    source: &Path,
    target: &Path,
) -> Result<(), String> {
    let source_c: CString = path_c_string(source)?;
    let target_c: CString = path_c_string(target)?;
    // `null()` is the null pointer: a bind mount has no filesystem name or data.
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND,
            std::ptr::null(),
        )
    };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not bind {} over {} for a private Cargo namespace: {}",
        source.display(),
        target.display(),
        std::io::Error::last_os_error()
    ));
}

/// What:
/// `fn ensure_shared_target(path: &Path) -> Result<(), String>` makes sure a file Cargo would create already exists
/// before the private file is bound over it.
/// Why:
/// A bind mount needs its target to exist,
/// and creating an empty lock or cache file in the shared home does not overwrite anything Cargo keeps there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureSharedTarget(path: string): void {
///   mkdirSync(dirname(path), { recursive: true });
///   closeSync(openSync(path, 'a'));
/// }
/// ```
fn ensure_shared_target(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            return format!(
                "could not make {} for a private Cargo namespace: {error}",
                parent.display()
            );
        })?;
    }
    match fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
    {
        Ok(_) => return Ok(()),
        Err(error) => {
            return Err(format!(
                "could not create the Cargo target {} for a private Cargo namespace: {error}",
                path.display()
            ));
        }
    }
}

/// What:
/// `fn mount_private_view() -> Result<(), String>` builds the namespace's Cargo home view.
/// Why:
/// The lock files are private,
/// the shared registry and git folders are copy-on-write overlays that upper layers receive any write offline Cargo
/// makes,
/// and the shared home's paths stay unchanged for build fingerprints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPrivateView(): void {
///   mount('tmpfs', state, 'tmpfs', 0, 'mode=700');
///   mount('overlay', join(cargoHome, 'registry'), 'overlay', 0, overlayOptions);
///   mount('overlay', join(cargoHome, 'git'), 'overlay', 0, overlayOptions);
///   bind(join(state, 'package-cache'), join(cargoHome, '.package-cache'));
/// }
/// ```
fn mount_private_view() -> Result<(), String> {
    let state_text: OsString = env::var_os(PRIVATE_STATE_VARIABLE)
        .ok_or_else(|| format!("{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"))?;
    if state_text.is_empty() {
        return Err(format!(
            "{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"
        ));
    }
    let state: PathBuf = PathBuf::from(state_text);
    fs::create_dir_all(&state).map_err(|error| {
        return format!(
            "could not make the private Cargo state folder {}: {error}",
            state.display()
        );
    })?;
    mount_call("tmpfs", &state, "tmpfs", 0, "mode=700")?;

    // `PathBuf` joins an owned path for each of the overlay's upper and work folders.
    let registry_upper: PathBuf = state.join("registry-upper");
    let registry_work: PathBuf = state.join("registry-work");
    let git_upper: PathBuf = state.join("git-upper");
    let git_work: PathBuf = state.join("git-work");
    for folder in [&registry_upper, &registry_work, &git_upper, &git_work] {
        fs::create_dir_all(folder).map_err(|error| {
            return format!(
                "could not make {} in the private Cargo namespace: {error}",
                folder.display()
            );
        })?;
    }
    let package_cache: PathBuf = state.join("package-cache");
    let package_cache_mutate: PathBuf = state.join("package-cache-mutate");
    let global_cache: PathBuf = state.join("global-cache");
    for file in [&package_cache, &package_cache_mutate, &global_cache] {
        // `.truncate(false)` keeps an existing private file's bytes; these are newly made empty files.
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(file)
            .map_err(|error| {
                return format!(
                    "could not make {} in the private Cargo namespace: {error}",
                    file.display()
                );
            })?;
    }

    let shared: PathBuf = shared_cargo_home()?;
    fs::create_dir_all(&shared).map_err(|error| {
        return format!(
            "could not make the shared Cargo home {}: {error}",
            shared.display()
        );
    })?;
    let shared_registry: PathBuf = shared.join("registry");
    let shared_git: PathBuf = shared.join("git");
    for folder in [&shared_registry, &shared_git] {
        fs::create_dir_all(folder).map_err(|error| {
            return format!(
                "could not make {} in the shared Cargo home: {error}",
                folder.display()
            );
        })?;
    }

    // `format!` builds the overlay's option text; the lower layer is the shared folder and writes go to the state.
    let registry_options: String = format!(
        "lowerdir={},upperdir={},workdir={}",
        shared_registry.display(),
        registry_upper.display(),
        registry_work.display(),
    );
    mount_call("overlay", &shared_registry, "overlay", 0, &registry_options)?;
    let git_options: String = format!(
        "lowerdir={},upperdir={},workdir={}",
        shared_git.display(),
        git_upper.display(),
        git_work.display(),
    );
    mount_call("overlay", &shared_git, "overlay", 0, &git_options)?;

    let shared_package_cache: PathBuf = shared.join(".package-cache");
    let shared_package_cache_mutate: PathBuf = shared.join(".package-cache-mutate");
    let shared_global_cache: PathBuf = shared.join(".global-cache");
    for target in [
        &shared_package_cache,
        &shared_package_cache_mutate,
        &shared_global_cache,
    ] {
        ensure_shared_target(target)?;
    }
    mount_bind(&package_cache, &shared_package_cache)?;
    mount_bind(&package_cache_mutate, &shared_package_cache_mutate)?;
    mount_bind(&global_cache, &shared_global_cache)?;
    return Ok(());
}

/// What:
/// `fn decode_mountinfo_path(raw: &str) -> PathBuf` turns one mount-point field of `/proc/self/mountinfo` into the path
/// the kernel named.
/// Why:
/// `/proc/self/mountinfo` writes spaces, tabs, newlines and backslashes in a path as `\040`, `\011`, `\012` and `\134`;
/// comparing the escaped text against a workspace path would miss the mount that matters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeMountinfoPath(raw: string): string {
///   return raw.replace(/\\([0-7]{3})/g, (_, octal) => String.fromCharCode(parseInt(octal, 8)));
/// }
/// ```
pub(crate) fn decode_mountinfo_path(raw: &str) -> PathBuf {
    // `as_bytes` lends the field's bytes so a path that is not UTF-8 can still be rebuilt byte for byte.
    let input: &[u8] = raw.as_bytes();
    // `Vec<u8>` (siblings: `&[u8]`, `[u8; N]`) is a growable list of bytes that owns the decoded path.
    let mut decoded: Vec<u8> = Vec::with_capacity(input.len());
    let mut index: usize = 0;
    while index < input.len() {
        // `b'\\'` is the backslash byte that introduces a three-digit octal escape.
        if input[index] == b'\\' && index + 3 < input.len() {
            // `input[index + 1]`..`input[index + 3]` are the three octal digits of the escape.
            let first: u8 = input[index + 1];
            let second: u8 = input[index + 2];
            let third: u8 = input[index + 3];
            let all_octal: bool = (b'0'..=b'7').contains(&first)
                && (b'0'..=b'7').contains(&second)
                && (b'0'..=b'7').contains(&third);
            if all_octal {
                // `u32` (siblings: `u8`, `u16`, `u64`, `usize`) holds the sum before the range check.
                let value: u32 = u32::from(first - b'0') * 64
                    + u32::from(second - b'0') * 8
                    + u32::from(third - b'0');
                if value <= 255 {
                    // `as u8` truncates, and the check above proves the value fits.
                    decoded.push(value as u8);
                    index += 4;
                    continue;
                }
            }
        }
        decoded.push(input[index]);
        index += 1;
    }
    // `OsString::from_vec` builds the operating-system string from the decoded bytes without a UTF-8 check.
    return PathBuf::from(OsString::from_vec(decoded));
}

/// What:
/// `fn is_under_worktrees(path: &Path) -> bool` says whether a mount point lies below a `.claude/worktrees` folder.
/// Why:
/// Only worktree clone mounts are detached;
/// the main checkout and the Cargo home stay in the namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isUnderWorktrees(path: string): boolean {
///   return path.includes('/.claude/worktrees/');
/// }
/// ```
fn is_under_worktrees(path: &Path) -> bool {
    // `as_bytes` lends the path's bytes; `windows` steps over every run of the same length.
    let bytes: &[u8] = path.as_os_str().as_bytes();
    let marker: &[u8] = b"/.claude/worktrees/";
    return bytes
        .windows(marker.len())
        .any(|window| return window == marker);
}

/// What:
/// `pub(crate) fn mounts_to_detach(mountinfo: &str, workspace_root: &Path) -> Vec<PathBuf>` picks the inherited worktree
/// mounts this namespace must detach.
/// Why:
/// A mount namespace copies every mount, including every other worktree's ZFS clone;
/// a copy in a private namespace does not follow the host's unmount and would block that worktree's removal until this
/// Cargo command ends (issue 6992).
/// The workspace this command builds stays mounted, and every other worktree mount is detached from this namespace only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountsToDetach(mountinfo: string, workspaceRoot: string): string[] {
///   return mountPoints(mountinfo).filter((mount) =>
///     isUnderWorktrees(mount) && !(workspaceRoot === mount || workspaceRoot.startsWith(mount + '/')));
/// }
/// ```
pub(crate) fn mounts_to_detach(
    mountinfo: &str,
    workspace_root: &Path,
) -> Vec<PathBuf> {
    // `canonicalize` resolves links in the workspace path so it compares equal to the kernel's mount point; when it
    // fails the path is used as given.
    let root: PathBuf = match fs::canonicalize(workspace_root) {
        Ok(found) => found,
        Err(_) => workspace_root.to_path_buf(),
    };
    // `Vec<PathBuf>` (sibling: `&[PathBuf]`) holds the paths to detach, in the order the mount table lists them.
    let mut selected: Vec<PathBuf> = Vec::new();
    for line in mountinfo.lines() {
        // `split_whitespace` yields the space-separated fields; the fifth is the mount point.
        let mut fields = line.split_whitespace();
        let _id = fields.next();
        let _parent = fields.next();
        let _major_minor = fields.next();
        let _root = fields.next();
        let Some(raw_mount_point) = fields.next() else {
            continue;
        };
        let mount_point: PathBuf = decode_mountinfo_path(raw_mount_point);
        if !is_under_worktrees(&mount_point) {
            continue;
        }
        // `starts_with` compares path components, so `/a/bc` does not start with `/a/b`.
        if root == mount_point || root.starts_with(&mount_point) {
            continue;
        }
        selected.push(mount_point);
    }
    return selected;
}

/// What:
/// `fn detach_other_worktree_mounts(arguments: &[OsString]) -> Result<(), String>` detaches every inherited worktree
/// mount except the one holding this command's workspace.
/// Why:
/// The namespace mounts are private, so detaching a mount here reaches no other process;
/// keeping no copy of another worktree's clone lets that worktree be removed while this Cargo command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachOtherWorktreeMounts(args: string[]): void {
///   for (const mount of mountsToDetach(readFileSync('/proc/self/mountinfo', 'utf8'), workspaceRoot(args))) {
///     umount2(mount, MNT_DETACH);
///   }
/// }
/// ```
fn detach_other_worktree_mounts(arguments: &[OsString]) -> Result<(), String> {
    // `let Some(..) else` returns early when the command names no workspace, which `requested` already refused to enter
    // a namespace for.
    let Some(root) = workspace_root_of(arguments) else {
        return Ok(());
    };
    let mountinfo: String = fs::read_to_string("/proc/self/mountinfo").map_err(|error| {
        return format!(
            "could not read /proc/self/mountinfo for a private Cargo namespace: {error}"
        );
    })?;
    for mount_point in mounts_to_detach(&mountinfo, &root) {
        let mount_c: CString = path_c_string(&mount_point)?;
        // What:     `unsafe { libc::umount2(..) }` detaches a mount from this namespace.
        // Why:      `MNT_DETACH` removes the mount and lazy-unmounts its subtree, in this private namespace only, and
        //           does not fail because a process has a file open under it.
        // Gotcha:   The pointer must stay valid for the call; `mount_c` owns it until the call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Node has no bindings for umount2(2).
        // ```
        let result: libc::c_int = unsafe { libc::umount2(mount_c.as_ptr(), libc::MNT_DETACH) };
        if result != 0 {
            let error: std::io::Error = std::io::Error::last_os_error();
            let code: Option<i32> = error.raw_os_error();
            if code == Some(libc::EINVAL) || code == Some(libc::ENOENT) {
                continue;
            }
            return Err(format!(
                "could not detach the worktree mount {} in a private Cargo namespace: {error}",
                mount_point.display()
            ));
        }
    }
    return Ok(());
}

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
