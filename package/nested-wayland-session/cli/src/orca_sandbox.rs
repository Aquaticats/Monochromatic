//! Builds the `bubblewrap` command line that isolates Orca.
//!
//! Orca refuses to start while another Orca runs for the same user (`pgrep -u <uid> -x orca`).
//! Running Orca under `bubblewrap --unshare-user --unshare-pid` gives it a user and process
//!  namespace that holds only the sandbox's own processes,
//!  so that check cannot see a desktop Orca or another session and Orca never stops one.
//! The sandbox also gets a private mount view with a fresh `/dev` (no audio devices),
//!  read-only system directories,
//!  and read-write bind mounts only for the session's own socket directories and Orca home.
//! The host's runtime directory,
//!  home directories,
//!  and sound devices are not visible.

/// Imports `OsString` for arguments that may carry non-UTF-8 paths.
use std::ffi::OsString;

/// Imports process construction and standard streams for the proc mount probe.
use std::process::{
    Command,
    Stdio,
};

/// Imports path ordering types for ancestor directory creation.
use std::{
    collections::BTreeSet,
    path::{
        Component,
        Path,
        PathBuf,
    },
};

/// Imports the layout owning the temporary home and diagnostic logs.
use crate::orca_layout::OrcaLayout;

/// The paths and addresses one Orca sandbox exposes.
///
/// What:
///      `pub struct OrcaSandboxContext<'a> { ... }`.
///  Borrows the runtime directory,
///  the nested Wayland socket,
///  the private session bus directory and address,
///  the accessibility bus directory and address,
///  the speech capture directory and address,
///  and the Orca layout.
/// Why:
///       The sandbox builder needs every path once and in one shape for both production and tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrcaSandboxContext = {
///   runtimeDirectory: string; waylandSocket: string; sessionBusDir: string; sessionBusAddress: string;
///   accessibilityBusDir: string; accessibilityBusAddress: string; speechDir: string; speechAddress: string;
///   layout: OrcaLayout;
/// };
/// ```
pub struct OrcaSandboxContext<'a> {
    /// `XDG_RUNTIME_DIR`,
    /// where the nested Wayland socket lives.
    pub runtime_directory: &'a Path,
    /// Path of the nested compositor's Wayland socket.
    pub wayland_socket: &'a Path,
    /// Directory of the private session bus socket and its configuration.
    pub session_bus_directory: &'a Path,
    /// Address a client sets in `DBUS_SESSION_BUS_ADDRESS`.
    pub session_bus_address: &'a str,
    /// Directory of the private accessibility bus socket.
    pub accessibility_bus_directory: &'a Path,
    /// Address a client sets in `AT_SPI_BUS_ADDRESS`.
    pub accessibility_bus_address: &'a str,
    /// Directory of the private speech capture socket and its files.
    pub speech_directory: &'a Path,
    /// Address a client sets in `SPEECHD_ADDRESS`.
    pub speech_address: &'a str,
    /// The temporary home,
    /// settings,
    /// and kept log paths.
    pub layout: &'a OrcaLayout,
}

/// Tests whether `bwrap` can mount a private `/proc` with this sandbox configuration.
///
/// What:
///      `pub fn bubblewrap_can_mount_proc(program: &Path, arguments: &[OsString]) -> bool`.
///  Runs the sandbox arguments up to `--` with `/usr/bin/true` as the command and reports
///  whether it exited successfully.
/// Why:
///       A rootless container on this kernel refuses mounting proc in a nested user namespace;
///       the same sandbox still works without `/proc`,
///       where Orca's `pgrep` check finds no other process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bubblewrapCanMountProc(program: string, args: string[]): boolean {
///   const separator = args.indexOf("--");
///   const probeArgs = [...args.slice(0, separator), "/usr/bin/true"];
///   return spawnSync(program, probeArgs).status === 0;
/// }
/// ```
#[must_use]
pub fn bubblewrap_can_mount_proc(
    program: &Path,
    arguments: &[OsString],
) -> bool {
    let Some(separator) = arguments
        .iter()
        .position(|argument| return argument == "--")
    else {
        return false;
    };
    let mut probe_arguments: Vec<OsString> = arguments[..separator].to_vec();
    probe_arguments.push(OsString::from("/usr/bin/true"));
    let status = Command::new(program)
        .args(&probe_arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    return matches!(status, Ok(exit_status) if exit_status.success());
}

/// Appends one argument to the `bubblewrap` argument vector.
fn push_argument(
    arguments: &mut Vec<OsString>,
    argument: &str,
) {
    arguments.push(OsString::from(argument));
}

/// Appends a two-argument option with a path value.
fn push_path_option(
    arguments: &mut Vec<OsString>,
    option: &str,
    value: &Path,
) {
    arguments.push(OsString::from(option));
    arguments.push(value.as_os_str().to_os_string());
}

/// Appends a two-value option such as `--symlink SRC DEST` or `--bind SRC DEST`.
fn push_path_pair(
    arguments: &mut Vec<OsString>,
    option: &str,
    first: &Path,
    second: &Path,
) {
    arguments.push(OsString::from(option));
    arguments.push(first.as_os_str().to_os_string());
    arguments.push(second.as_os_str().to_os_string());
}

/// Appends a `--setenv KEY VALUE` pair with owned string values.
fn push_env_string(
    arguments: &mut Vec<OsString>,
    key: &str,
    value: &str,
) {
    arguments.push(OsString::from("--setenv"));
    arguments.push(OsString::from(key));
    arguments.push(OsString::from(value));
}

/// Appends a `--setenv KEY VALUE` pair with path or OS-string values.
fn push_env_os(
    arguments: &mut Vec<OsString>,
    key: &str,
    value: &std::ffi::OsStr,
) {
    arguments.push(OsString::from("--setenv"));
    arguments.push(OsString::from(key));
    arguments.push(value.to_os_string());
}

/// Adds a separate read-only bind for `/usr` and `/etc` and mirrors the merged-usr top-level paths.
///
/// What:
///      `fn add_system_binds(arguments: &mut Vec<OsString>)`.
///  Binds `/usr` and `/etc` read-only,
///  copies `/bin`,
///  `/lib`,
///  `/lib64`,
///  and `/sbin` as symlinks when they are symlinks or read-only binds when they are directories.
/// Why:
///       The sandbox root has no host `/` bind,
///  so it needs the system trees Orca and Python read,
///  but not the host's `/home`,
///  `/run`,
///  or `/var`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addSystemBinds(args: string[]): void {
///   args.push("--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc");
///   for (const link of ["/bin", "/lib", "/lib64", "/sbin"]) { ...add symlink or ro-bind... }
/// }
/// ```
fn add_system_binds(arguments: &mut Vec<OsString>) {
    let usr = Path::new("/usr");
    let etc = Path::new("/etc");
    push_path_pair(arguments, "--ro-bind", usr, usr);
    push_path_pair(arguments, "--ro-bind", etc, etc);
    for top_level in ["/bin", "/lib", "/lib64", "/sbin"] {
        let destination = Path::new(top_level);
        let Ok(metadata) = std::fs::symlink_metadata(destination) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            if let Ok(target) = std::fs::read_link(destination) {
                arguments.push(OsString::from("--symlink"));
                arguments.push(target.as_os_str().to_os_string());
                arguments.push(OsString::from(top_level));
            }
            continue;
        }
        if metadata.is_dir() {
            push_path_pair(arguments, "--ro-bind", destination, destination);
        }
    }
}

/// Collects every ancestor directory of the bind paths that the sandbox root must create.
///
/// What:
///      `fn sandbox_directories(context: &OrcaSandboxContext) -> BTreeSet<PathBuf>`.
///  Adds every non-root ancestor of each bound directory and of the Wayland socket,
///  leaving paths already provided by `/usr`,
///  `/etc`,
///  `/dev`,
///  `/proc`,
///  or `/tmp` out.
/// Why:
///       A bind mount needs its destination directory to exist inside the sandbox;
///  creating empty parents exposes no host files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sandboxDirectories(ctx): Set<string> {
///   const dirs = new Set<string>();
///   for (const path of [ctx.runtimeDirectory, ctx.waylandSocket.parent, ctx.sessionBusDir, ctx.accessibilityBusDir, ctx.speechDir, ctx.layout.homeDir(), ctx.layout.logDir()]) {
///     for (let dir = path; dir !== "/"; dir = dirname(dir)) {
///       if (["/usr", "/etc", "/dev", "/proc", "/tmp"].some(root => dir === root || dir.startsWith(root + "/"))) continue;
///       dirs.add(dir);
///     }
///   }
///   return dirs;
/// }
/// ```
fn sandbox_directories(context: &OrcaSandboxContext<'_>) -> BTreeSet<PathBuf> {
    let mut directories: BTreeSet<PathBuf> = BTreeSet::new();
    let mut candidates: Vec<&Path> = vec![
        context.runtime_directory,
        context.session_bus_directory,
        context.accessibility_bus_directory,
        context.speech_directory,
        context.layout.home_dir(),
        context.layout.log_dir(),
    ];
    if let Some(parent) = context.wayland_socket.parent() {
        candidates.push(parent);
    }
    for candidate in candidates {
        for ancestor in candidate.ancestors() {
            if ancestor == Path::new("/") {
                break;
            }
            if is_system_directory(ancestor) {
                continue;
            }
            directories.insert(ancestor.to_path_buf());
        }
    }
    return directories;
}

/// Answers whether a path belongs to a directory the sandbox already provides read-only or as tmpfs.
fn is_system_directory(path: &Path) -> bool {
    for system in ["/usr", "/etc", "/dev", "/proc", "/tmp"] {
        let root = Path::new(system);
        if path == root || path.starts_with(root) {
            return true;
        }
    }
    return false;
}

/// Sorts ancestor directories so parents are created before their children.
fn sorted_by_depth(directories: BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = directories.into_iter().collect();
    list.sort_by_key(|path| {
        let depth = path
            .components()
            .filter(|component| return matches!(component, Component::Normal(_)))
            .count();
        return (depth, path.clone());
    });
    return list;
}

/// Builds the full `bubblewrap` argument vector that runs Orca in the sandbox.
///
/// What:
///      `pub fn build_bubblewrap_arguments(context: &OrcaSandboxContext, orca_program: &Path, mount_proc: bool) -> Vec<OsString>`.
///  Produces the arguments for `bwrap` after the executable name,
///  ending with `--`,
///      `orca`,
///      `--debug-file`,
///      and the kept debug log path.
///  `mount_proc` controls whether a private `/proc` is mounted inside the process namespace;
///  a rootless container whose kernel refuses proc mounts uses the `false` form.
/// Why:
///       The process starter and the unit tests read the same list,
///  so the isolation options and environment cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildBubblewrapArguments(ctx, orcaProgram, mountProc): string[] {
///   return ["--die-with-parent", "--new-session", "--unshare-user", "--unshare-pid", ...systemBinds, "--dev", "/dev", ...(mountProc ? ["--proc", "/proc"] : []), "--tmpfs", "/tmp",
///     ...dirOptions, ...binds, "--clearenv", ...envOptions, "--chdir", "/", "--", orcaProgram, "--debug-file", ctx.layout.debugLog()];
/// }
/// ```
#[must_use]
pub fn build_bubblewrap_arguments(
    context: &OrcaSandboxContext<'_>,
    orca_program: &Path,
    mount_proc: bool,
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = Vec::new();
    push_argument(&mut arguments, "--die-with-parent");
    push_argument(&mut arguments, "--new-session");
    push_argument(&mut arguments, "--unshare-user");
    push_argument(&mut arguments, "--unshare-pid");
    add_system_binds(&mut arguments);
    push_path_option(&mut arguments, "--dev", Path::new("/dev"));
    if mount_proc {
        push_path_option(&mut arguments, "--proc", Path::new("/proc"));
    }
    push_path_option(&mut arguments, "--tmpfs", Path::new("/tmp"));
    for directory in sorted_by_depth(sandbox_directories(context)) {
        push_path_option(&mut arguments, "--dir", &directory);
    }
    let bindings: [&Path; 5] = [
        context.session_bus_directory,
        context.accessibility_bus_directory,
        context.speech_directory,
        context.layout.home_dir(),
        context.layout.log_dir(),
    ];
    for directory in bindings {
        push_path_pair(&mut arguments, "--bind", directory, directory);
    }
    push_path_pair(
        &mut arguments,
        "--bind",
        context.wayland_socket,
        context.wayland_socket,
    );
    push_argument(&mut arguments, "--clearenv");
    push_env_os(
        &mut arguments,
        "HOME",
        context.layout.home_dir().as_os_str(),
    );
    push_env_os(
        &mut arguments,
        "XDG_CONFIG_HOME",
        context.layout.config_home().as_os_str(),
    );
    push_env_os(
        &mut arguments,
        "XDG_DATA_HOME",
        context.layout.data_home().as_os_str(),
    );
    push_env_os(
        &mut arguments,
        "XDG_CACHE_HOME",
        context.layout.cache_home().as_os_str(),
    );
    push_env_os(
        &mut arguments,
        "XDG_STATE_HOME",
        context.layout.state_home().as_os_str(),
    );
    push_env_os(
        &mut arguments,
        "XDG_RUNTIME_DIR",
        context.runtime_directory.as_os_str(),
    );
    let wayland_name = context
        .wayland_socket
        .file_name()
        .unwrap_or_else(|| return std::ffi::OsStr::new("wayland-0"));
    push_env_os(&mut arguments, "WAYLAND_DISPLAY", wayland_name);
    push_env_string(
        &mut arguments,
        "DBUS_SESSION_BUS_ADDRESS",
        context.session_bus_address,
    );
    push_env_string(
        &mut arguments,
        "AT_SPI_BUS_ADDRESS",
        context.accessibility_bus_address,
    );
    push_env_string(&mut arguments, "SPEECHD_ADDRESS", context.speech_address);
    push_env_string(&mut arguments, "GSETTINGS_BACKEND", "keyfile");
    push_env_string(
        &mut arguments,
        "GSETTINGS_SCHEMA_DIR",
        "/usr/share/glib-2.0/schemas",
    );
    push_env_string(&mut arguments, "PATH", "/usr/bin:/bin");
    push_env_string(&mut arguments, "LANG", "C.UTF-8");
    push_env_string(&mut arguments, "LC_ALL", "C.UTF-8");
    push_env_string(&mut arguments, "TMPDIR", "/tmp");
    push_path_option(&mut arguments, "--chdir", Path::new("/"));
    push_argument(&mut arguments, "--");
    arguments.push(orca_program.as_os_str().to_os_string());
    push_argument(&mut arguments, "--debug-file");
    arguments.push(context.layout.debug_log().as_os_str().to_os_string());
    return arguments;
}

/// Unit tests for the sandbox argument builder.
#[cfg(test)]
#[path = "orca_sandbox_tests.rs"]
mod tests;
