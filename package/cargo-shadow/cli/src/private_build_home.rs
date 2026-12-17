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

use std::env;
use std::ffi::CString;
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

/// The variable the subagent driver gives every Pi run:
/// a folder inside the run folder where the private Cargo state lives.
pub const PRIVATE_STATE_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_CARGO_STATE";

/// The variable that carries a re-executed shadow's stage through `unshare`.
pub const REENTER_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_NAMESPACE_STAGE";

/// The variable that tells `main.rs` a re-executed binary still runs in shadow mode.
pub const REEXECUTED_AS_CARGO_VARIABLE: &str = "CARGO_SHADOW_REEXECUTED_AS_CARGO";

/// The stage that creates the namespace mounts and then starts the second stage without capabilities.
const STAGE_MOUNT: &str = "1";

/// The verbs that only build, test, lint or read a workspace offline,
/// and so may run in the private namespace.
/// `fetch`, `update`, `add`, `remove`, `vendor`, `package`, `publish`, `info` and the other online or registry-writing
/// verbs stay on the shared Cargo home and its lock.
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
/// `pub fn stage_from_environment() -> Option<String>` returns the stage when this process is a re-executed shadow.
/// Why:
/// `main.rs` starts shadow mode for this variable even under the binary's own name,
/// and `run_shim` dispatches before the recursion guards run again.
pub fn stage_from_environment() -> Option<String> {
    return env::var(REENTER_VARIABLE).ok();
}

/// What:
/// `pub fn requested(arguments: &[OsString]) -> bool` says whether this command should enter the private namespace.
/// Why:
/// The driver gives every Pi run a private state folder and the shadow decides whether the command is safe to take
/// offline on a copy-on-write view of the shared Cargo home.
pub fn requested(arguments: &[OsString]) -> bool {
    let state: Option<OsString> = env::var_os(PRIVATE_STATE_VARIABLE);
    let Some(state_folder) = state else {
        return false;
    };
    if state_folder.is_empty() {
        return false;
    }
    let Some(verb) = crate::verb::find_verb(arguments) else {
        return false;
    };
    if !PRIVATE_VERBS.contains(&verb.as_str()) {
        return false;
    }
    let words: Vec<String> = crate::verb::words_before_double_dash(arguments);
    for word in &words {
        if crate::verb::HELP_OR_VERSION_WORDS.contains(&word.as_str()) {
            return false;
        }
    }
    if verb == crate::verb::HELP_VERB {
        return false;
    }
    let current: PathBuf = match env::current_dir() {
        Ok(found) => found,
        Err(_) => return false,
    };
    let start: PathBuf = crate::shadow_step::start_dir(arguments, &current);
    let Some(root) = crate::workspace::find_cargo_root(&start) else {
        return false;
    };
    return root.join(crate::constants::LOCKFILE_NAME).is_file();
}

/// What:
/// `pub fn enter(arguments: &[OsString]) -> i32` re-executes this binary under `unshare` in a private namespace and
/// returns its status.
/// Why:
/// The namespace belongs to the whole Cargo command and its children,
/// so the re-execution wraps the shadow before the install step and the real Cargo start.
pub fn enter(arguments: &[OsString]) -> i32 {
    let executable: PathBuf = match env::current_exe() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("cargo-shadow: could not find its own executable for a private Cargo namespace: {error}");
            return 1;
        }
    };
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
pub fn run_stage(
    arguments: &[OsString],
    stage: &str,
) -> i32 {
    if stage != STAGE_MOUNT {
        eprintln!("cargo-shadow: a private Cargo namespace was started with an unknown stage `{stage}`");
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
/// capabilities, keeping the namespace's mount view.
/// Why:
/// The mounts need the capabilities of the new user namespace;
/// Cargo and the programs it starts are ordinary processes of this account and should see no capabilities.
fn start_inside_without_capabilities(arguments: &[OsString]) -> i32 {
    let executable: PathBuf = match env::current_exe() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("cargo-shadow: could not find its own executable for a private Cargo namespace: {error}");
            return 1;
        }
    };
    let uid: String = unsafe { libc::geteuid() }.to_string();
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
            eprintln!("cargo-shadow: could not drop the private namespace's capabilities with setpriv: {error}");
            return 1;
        }
    }
}

/// What:
/// `fn shared_cargo_home() -> Result<PathBuf, String>` names the Cargo home this command's environment uses.
/// Why:
/// The private namespace overlays and mounts inside that home so Cargo's paths and build fingerprints stay the same.
fn shared_cargo_home() -> Result<PathBuf, String> {
    if let Some(home) = env::var_os("CARGO_HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home));
    }
    match env::var_os("HOME") {
        Some(home) if !home.is_empty() => return Ok(PathBuf::from(home).join(".cargo")),
        _ => return Err(String::from("neither CARGO_HOME nor HOME names a Cargo home")),
    }
}

/// What:
/// `fn path_c_string(path: &Path) -> Result<CString, String>` converts a path to the bytes the kernel takes.
/// Why:
/// Every mount call needs a NUL-terminated path.
fn path_c_string(path: &Path) -> Result<CString, String> {
    return CString::new(path.as_os_str().as_bytes())
        .map_err(|_| format!("a path for a private Cargo mount holds a NUL byte: {}", path.display()));
}

/// What:
/// `fn mount_call(source, target, filesystem, flags, data) -> Result<(), String>` makes one mount syscall and names a
/// failure with its operands.
/// Why:
/// The private view is made of tmpfs, overlay and bind mounts,
/// and a failure must say which mount failed without hiding the kernel's error.
fn mount_call(
    source: &str,
    target: &Path,
    filesystem: &str,
    flags: libc::c_ulong,
    data: &str,
) -> Result<(), String> {
    let source_c: CString = CString::new(source)
        .map_err(|_| format!("a mount source for a private Cargo namespace holds a NUL byte: {source}"))?;
    let filesystem_c: CString = CString::new(filesystem)
        .map_err(|_| format!("a mount filesystem for a private Cargo namespace holds a NUL byte: {filesystem}"))?;
    let data_c: CString = CString::new(data)
        .map_err(|_| format!("mount data for a private Cargo namespace holds a NUL byte: {data}"))?;
    let target_c: CString = path_c_string(target)?;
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
fn mount_bind(
    source: &Path,
    target: &Path,
) -> Result<(), String> {
    let source_c: CString = path_c_string(source)?;
    let target_c: CString = path_c_string(target)?;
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
fn ensure_shared_target(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not make {} for a private Cargo namespace: {error}", parent.display()))?;
    }
    match fs::OpenOptions::new().write(true).create(true).truncate(false).open(path) {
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
fn mount_private_view() -> Result<(), String> {
    let state_text: OsString = env::var_os(PRIVATE_STATE_VARIABLE)
        .ok_or_else(|| format!("{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"))?;
    if state_text.is_empty() {
        return Err(format!("{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"));
    }
    let state: PathBuf = PathBuf::from(state_text);
    fs::create_dir_all(&state)
        .map_err(|error| format!("could not make the private Cargo state folder {}: {error}", state.display()))?;
    mount_call("tmpfs", &state, "tmpfs", 0, "mode=700")?;

    let registry_upper: PathBuf = state.join("registry-upper");
    let registry_work: PathBuf = state.join("registry-work");
    let git_upper: PathBuf = state.join("git-upper");
    let git_work: PathBuf = state.join("git-work");
    for folder in [&registry_upper, &registry_work, &git_upper, &git_work] {
        fs::create_dir_all(folder)
            .map_err(|error| format!("could not make {} in the private Cargo namespace: {error}", folder.display()))?;
    }
    let package_cache: PathBuf = state.join("package-cache");
    let package_cache_mutate: PathBuf = state.join("package-cache-mutate");
    let global_cache: PathBuf = state.join("global-cache");
    for file in [&package_cache, &package_cache_mutate, &global_cache] {
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(file)
            .map_err(|error| format!("could not make {} in the private Cargo namespace: {error}", file.display()))?;
    }

    let shared: PathBuf = shared_cargo_home()?;
    fs::create_dir_all(&shared)
        .map_err(|error| format!("could not make the shared Cargo home {}: {error}", shared.display()))?;
    let shared_registry: PathBuf = shared.join("registry");
    let shared_git: PathBuf = shared.join("git");
    for folder in [&shared_registry, &shared_git] {
        fs::create_dir_all(folder)
            .map_err(|error| format!("could not make {} in the shared Cargo home: {error}", folder.display()))?;
    }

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
    for target in [&shared_package_cache, &shared_package_cache_mutate, &shared_global_cache] {
        ensure_shared_target(target)?;
    }
    mount_bind(&package_cache, &shared_package_cache)?;
    mount_bind(&package_cache_mutate, &shared_package_cache_mutate)?;
    mount_bind(&global_cache, &shared_global_cache)?;
    return Ok(());
}

/// What:
/// `pub(crate) fn verb_is_private(verb: &str) -> bool` says whether one command word is safe in the private view.
/// Why:
/// The unit tests check the fixed list without starting `unshare`.
#[cfg(test)]
pub(crate) fn verb_is_private(verb: &str) -> bool {
    return PRIVATE_VERBS.contains(&verb);
}

/// What:
/// The unit tests of the private Cargo view's verb list.
/// Why:
/// The list decides which commands enter `unshare` and run offline, and the online verbs must stay on the shared lock.
#[cfg(test)]
#[path = "private_build_home_tests.rs"]
mod private_build_home_tests;
