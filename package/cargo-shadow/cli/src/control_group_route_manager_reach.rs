//! What:
//! The read that tells a host where no user manager can be reached from a host whose manager is there and did not answer
//! for a moment,
//! and the controls of that read.
//! Why:
//! The discovery asks its question again when an ask fails,
//! five times and two hundred milliseconds apart,
//! and that span is sized to a manager's reexec (issue 6623).
//! Where no manager can be reached at all,
//! every ask refuses at once and the whole span is spent,
//! which was about 0.88 s against a released binary's about 0.04 s for one `cargo-shadow install --dry-run`
//! (README,
//! "Development";
//! issue 6629).
//! A manager that is there and did not answer for a moment must still be asked again,
//! so the two are told apart by what this process reads before it asks again:
//! the runtime directory and the bus address the ask would see,
//! and the names they hold.
//! Never by the words of a refusal,
//! which come from the system's own message catalogue and follow the locale.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control_group_route_manager_reach.ts: aRefusalThatEndsTheAsking(settings, lastReason): string | undefined
//! ```

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system string type (its siblings are `String`,
/// which must be UTF-8,
/// and `&OsStr`,
/// which is borrowed).
/// Why:
/// An environment variable's value is not promised to be UTF-8,
/// and a path read from it is used as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one type for this: string
/// ```
use std::ffi::OsString;
/// What:
/// `use std::fs;` imports the standard library's file-system module so this file can name it unqualified.
/// Why:
/// Whether one of the places an ask could be carried over is there is one `stat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::ffi::OsStringExt;` imports the trait that builds an `OsString` from the raw bytes of an environment entry.
/// Why:
/// The value of `XDG_RUNTIME_DIR` in a process's environment is not promised to be UTF-8,
/// and this read compares it as the path the manager was started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads bytes and decodes them as UTF-8; this crate keeps the operating system's bytes
/// ```
use std::os::unix::ffi::OsStringExt;
/// What:
/// `use std::os::unix::fs::FileTypeExt;` imports the trait that adds `is_socket` to a file's type,
/// which the plain type leaves out on purpose.
/// Why:
/// Only a socket carries an ask,
/// so a file's kind,
/// not only its name,
/// is what the read looks at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';   // statSync(...).isSocket()
/// ```
use std::os::unix::fs::FileTypeExt;
/// What:
/// `use std::os::unix::fs::MetadataExt;` imports the trait that adds the owner's user number to file metadata.
/// Why:
/// Only a process of this same user is a user manager this process could ask,
/// so a process table entry of another user is not a manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';   // statSync(path).uid
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types (their sibling is `&Path`,
/// which is the same borrowed type under another name).
/// Why:
/// Each place a transport names is built from a directory and a name,
/// so each one is owned here,
/// while the check of what kind of thing it is lends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one type for this: string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use crate::control_group_route_discovery::RouteSettings;` imports the settings an ask of the manager is made with.
/// Why:
/// Those settings carry the environment a control plants,
/// and the read must see the one the ask would see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RouteSettings } from 'crate/control_group_route_discovery';
/// ```
use crate::control_group_route_discovery::RouteSettings;

/// The environment variable that names the directory where a user's manager keeps its own files and sockets.
/// Why:
/// `systemctl --user` looks there for the transport to its manager,
/// so its absence is the first of the two ways a host has no manager to reach.
pub(crate) const RUNTIME_DIRECTORY_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// The environment variable that names the bus a user's programs ask their manager over.
/// Why:
/// It is the other half of the address `systemctl --user` builds,
/// and what the manager's own words name where neither is set.
/// Where it is set it is preferred over `$XDG_RUNTIME_DIR/bus` for the session bus
/// (`bus_set_address_user` at `src/libsystemd/sd-bus/sd-bus.c:1373-1398` at v262).
pub(crate) const SESSION_BUS_VARIABLE: &str = "DBUS_SESSION_BUS_ADDRESS";

/// Where inside the runtime directory the manager keeps its own socket (`unix:path=$XDG_RUNTIME_DIR/systemd/private`),
/// which is the transport `systemctl --user` takes first.
/// Why:
/// It is the answer to whether a manager is there where the runtime directory is set,
/// and it is the only transport systemd 262 takes there at all.
/// `bus_connect_transport_systemd` sends a user-scope ask to `bus_connect_user_systemd` (`src/shared/bus-util.c:519-524` at
/// v262),
/// which connects `unix:path=$XDG_RUNTIME_DIR/systemd/private` and returns its failure rather than falling back
/// (`src/shared/bus-util.c:266-300`),
/// and systemd 255's copy of the same function falls back to the session bus where that connect fails
/// (`src/shared/bus-util.c:234-268`).
pub(crate) const MANAGER_SOCKET: &str = "systemd/private";

/// Where inside the runtime directory the socket of the user bus is (`unix:path=$XDG_RUNTIME_DIR/bus`,
/// sd-bus's `DEFAULT_USER_BUS_ADDRESS_FMT`):
/// the transport a systemd older than 262 falls back to where the manager's own socket cannot be connected and no bus address
/// is set.
/// Why:
/// A host that has a bus has this,
/// and a systemd 255 that cannot connect the private socket answers over it (`src/shared/bus-util.c:234-268` at v255,
/// `return sd_bus_default_user(ret_bus)` at `:244` and at `:260`),
/// while a systemd 262 never takes it (`src/shared/bus-util.c:266-300` at v262).
/// The read counts it because the package runs beside both.
/// Where `$DBUS_SESSION_BUS_ADDRESS` is set,
/// sd-bus takes the address rather than this name
/// (`bus_set_address_user` at `src/libsystemd/sd-bus/sd-bus.c:1373-1398` at v262 and `:1336-1361` at v255),
/// so this name is not a transport such a host can take.
pub(crate) const SESSION_BUS_SOCKET: &str = "bus";

/// What inside the runtime directory shows that a manager keeps its files there,
/// whether or not its socket is there at this instant.
/// Why:
/// A reexec of the manager unlinks and rebinds its socket for a moment,
/// 0.17 ms to 0.28 ms of one measured in a container of its own on 2026-11-27,
/// and a read that took that moment for "no manager" would break the asking again across a reexec.
/// The directory stays for the whole reexec,
/// so it is what says a manager was there and keeps its files,
/// and a host that never had one has neither.
pub(crate) const MANAGER_FILES_DIRECTORY: &str = "systemd";

/// What:
/// `pub(crate) fn a_refusal_that_ends_the_asking(settings, last_reason) -> Option<String>` says what a failure should refuse
/// with where no user manager can be reached,
/// and `None` where one can be or where this process cannot tell.
/// Why:
/// A host with no manager refuses the same way every time,
/// so putting the question again spends the whole span on a host that has already answered (issue 6629),
/// while a moment of a manager that is there must still be asked through.
/// The words are the failure's own,
/// and then what this read found,
/// so a run that goes on in the weaker path still names the manager's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRefusalThatEndsTheAsking(settings: RouteSettings, lastReason: string): string | undefined
/// ```
pub(crate) fn a_refusal_that_ends_the_asking(
    settings: &RouteSettings,
    last_reason: &str,
) -> Option<String> {
    // Why this process reads that no manager can be reached, where it does.
    let why: String = why_no_manager_can_be_reached(settings)?;
    // `Some(...)`: the refusal to end the asking with, which names the failure and then the read.
    return Some(format!(
        "{last_reason}; no user manager can be reached ({why})"
    ));
}

/// What:
/// `fn why_no_manager_can_be_reached(settings) -> Option<String>` names what was read where nothing on this host could carry an
/// ask to a user manager,
/// and answers `None` where something could,
/// or where what is named cannot be looked for.
/// Why:
/// The two cases are told apart by what is on disk and in the environment,
/// and `None` is the answer that keeps the asking again,
/// because a wrong "nothing here" would turn a reexec into a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyNoManagerCanBeReached(settings: RouteSettings): string | undefined
/// ```
fn why_no_manager_can_be_reached(settings: &RouteSettings) -> Option<String> {
    // The runtime directory the ask would see, where it names one.
    let runtime_directory: Option<OsString> =
        a_variable_the_ask_would_see(settings, RUNTIME_DIRECTORY_VARIABLE);
    // The bus address the ask would see, where it names one.
    let bus_address: Option<OsString> =
        a_variable_the_ask_would_see(settings, SESSION_BUS_VARIABLE);
    if runtime_directory.is_none() && bus_address.is_none() {
        // Neither is set: `systemctl --user` refuses with the words that say so, and nothing here names a transport at all.
        return Some(format!(
            "neither ${RUNTIME_DIRECTORY_VARIABLE} nor ${SESSION_BUS_VARIABLE} is set"
        ));
    }
    // Every socket an ask could be carried over.
    let mut sockets: Vec<PathBuf> = Vec::new();
    // Where the manager keeps its files, where a runtime directory names a place for them.
    let mut manager_files: Option<PathBuf> = None;
    if let Some(directory) = &runtime_directory {
        // The directory the variable names, as a path this process can look at.
        let root: PathBuf = PathBuf::from(directory);
        // What:     `root.join(MANAGER_SOCKET)` is the manager's own socket, the transport `systemctl --user` takes first where
        //           `$XDG_RUNTIME_DIR` is set.
        // Why:      Where it connects, that is the transport the ask went over, on systemd 262 and 255 alike.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sockets.push(path.join(root, 'systemd/private'))
        // ```
        sockets.push(root.join(MANAGER_SOCKET));
        // What:     `bus_address.is_none()` is the condition under which `root.join(SESSION_BUS_SOCKET)` is a transport an ask
        //           can take: sd-bus prefers `$DBUS_SESSION_BUS_ADDRESS` to the user bus socket where the address is set.
        // Why:      A read that counted the bus socket beside a bus address would keep the asking again on a host whose only
        //           named transport is the address: with both variables set, systemd 262 takes `systemd/private` alone (measured
        //           read-only on this host and in a container of systemd 262.2 on 2026-11-27) and systemd 255 falls back to the
        //           address (read from `src/shared/bus-util.c:244` and `:260` at v255, where no manager of 255 was measured),
        //           and neither takes the bus socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (busAddress === undefined) sockets.push(path.join(root, 'bus'))
        // ```
        if bus_address.is_none() {
            // What:     `sockets.push(root.join(SESSION_BUS_SOCKET))` adds the user bus socket as a place an ask could be carried
            //           over.
            // Why:      A systemd 255 falls back to it where the private socket cannot be connected and no address is set.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sockets.push(path.join(root, 'bus'))
            // ```
            sockets.push(root.join(SESSION_BUS_SOCKET));
        }
        manager_files = Some(root.join(MANAGER_FILES_DIRECTORY));
    }
    if let Some(address) = &bus_address {
        // `?`: an address this process cannot read as socket paths is a transport it cannot judge, so nothing is claimed about
        // it and the answer is that a manager may be there.
        let found: Vec<PathBuf> = paths_in_a_bus_address(address)?;
        for path in found {
            sockets.push(path);
        }
    }
    // Whether a socket or the manager's directory is there, which is the first sign that a manager could be behind it.
    let mut one_is_there: bool = false;
    // Whether one of those socket files is bound to a socket the kernel still holds.
    let mut a_socket_is_bound: bool = false;
    // Every place that was read, in the words the refusal names them with.
    let mut read: Vec<String> = Vec::new();
    for path in &sockets {
        read.push(path.display().to_string());
        if is_a_socket(path) {
            one_is_there = true;
            if a_socket_is_bound_in_the_kernel_table(path, &settings.proc_root) {
                a_socket_is_bound = true;
            }
        }
    }
    if let Some(path) = &manager_files {
        read.push(path.display().to_string());
        if a_directory_is_there(path) {
            one_is_there = true;
        }
    }
    if !one_is_there {
        // `Some(...)`: nothing an ask could be carried over is there, and every place that was read is named.
        return Some(format!(
            "nothing an ask could be carried over is there: {}",
            read.join(", ")
        ));
    }
    // The runtime directory the ask names, where it names one.
    let runtime_path: Option<PathBuf> = match &runtime_directory {
        Some(value) => Some(PathBuf::from(value)),
        None => None,
    };
    if a_socket_is_bound
        || a_user_manager_process_is_alive(&settings.proc_root, runtime_path.as_deref())
    {
        return None;
    }
    // `Some(...)`: what was there is left behind by a manager that is gone, and the refusal names it.
    return Some(format!(
        "a user manager's socket or files are there and no user manager process is alive ({})",
        read.join(", ")
    ));
}

/// What:
/// `fn is_a_socket(path: &Path) -> bool` says whether a path is a socket of the file system (its siblings are
/// `is_dir` and `is_file`,
/// and a plain file at a socket's name is neither a transport nor a manager).
/// Why:
/// A file that is not a socket carries no ask,
/// so reading its name as a transport would keep the asking again on a host where nothing can be reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isASocket(path: string): boolean
/// ```
fn is_a_socket(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(found) => return found.file_type().is_socket(),
        Err(_) => return false,
    }
}

/// What:
/// `fn a_socket_is_bound_in_the_kernel_table(path, proc_root) -> bool` says whether a socket file at `path` is still bound to a
/// socket the kernel holds.
/// Why:
/// A socket file outlives the manager that bound it,
/// so the file's presence alone cannot tell a dead manager from a moment of reexec (issue 6629's reopened residue).
/// A connection attempt cannot tell them apart either:
/// both answer `Connection refused`.
/// The kernel's own table of unix sockets does:
/// a bound socket has a line whose path column is `path` while it is bound,
/// and a socket file with nothing behind it has no line at all.
/// Measured 2026-12-17 in a container whose manager reexecuted five times:
/// every refused ask that found the manager's socket file present found its path in `/proc/net/unix` too,
/// while a container whose manager was killed and left its socket file behind
/// had no line for `/run/user/0/systemd/private` or any other path under its runtime directory.
/// A table that cannot be read answers true,
/// so an unreadable table keeps the asking again rather than refusing a reexec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSocketIsBoundInTheKernelTable(path: string, procRoot: string): boolean
/// ```
fn a_socket_is_bound_in_the_kernel_table(
    path: &Path,
    proc_root: &Path,
) -> bool {
    let Ok(table) = fs::read(proc_root.join("net").join("unix")) else {
        // The table cannot be read here, so what is there may be a manager and the answering keeps the asking again.
        return true;
    };
    let wanted: Vec<u8> = path.to_string_lossy().as_bytes().to_vec();
    let mut from: usize = 0;
    let mut at: usize = 0;
    while at <= table.len() {
        if at == table.len() || table[at] == b'\n' {
            if a_line_of_the_unix_table_is_bound_at(&table[from..at], &wanted) {
                return true;
            }
            from = at.saturating_add(1);
        }
        at += 1;
    }
    return false;
}

/// What:
/// `fn a_line_of_the_unix_table_is_bound_at(line, wanted) -> bool` says whether one line of `/proc/net/unix` holds `wanted` in its
/// path column.
/// Why:
/// The table is the kernel's own answer to whether the socket file has a socket behind it,
/// and a line with fewer columns than a named socket holds no path to match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLineOfTheUnixTableIsBoundAt(line: Uint8Array, wanted: Uint8Array): boolean
/// ```
fn a_line_of_the_unix_table_is_bound_at(
    line: &[u8],
    wanted: &[u8],
) -> bool {
    let mut columns: usize = 0;
    let mut path_column: Option<&[u8]> = None;
    for column in line.split(u8::is_ascii_whitespace) {
        if column.is_empty() {
            continue;
        }
        path_column = Some(column);
        columns += 1;
    }
    if columns < 8 {
        return false;
    }
    let Some(path) = path_column else {
        return false;
    };
    return path == wanted;
}

/// What:
/// `fn a_user_manager_process_is_alive(proc_root, runtime_directory) -> bool` says whether the process table has a live
/// `systemd --user` process of this user,
/// and for the named runtime directory when one is named.
/// Why:
/// A manager leaving its socket file or its `systemd` directory behind has no process,
/// while a manager in a reexec still has its process through the whole window (measured 2026-12-17 in a container whose manager
/// reexecuted five times:
/// its process stayed in `/proc` in every sample,
/// including every refused ask).
/// A process table that cannot be read counts as alive so a reexec is never refused,
/// and a manager whose environment cannot be read counts as alive for the same reason.
/// When a runtime directory is named,
/// the manager's own `XDG_RUNTIME_DIR` names which directory it serves,
/// so a live manager of another runtime directory does not hide a dead one here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aUserManagerProcessIsAlive(procRoot: string, runtimeDirectory?: string): boolean
/// ```
fn a_user_manager_process_is_alive(
    proc_root: &Path,
    runtime_directory: Option<&Path>,
) -> bool {
    let Ok(entries) = fs::read_dir(proc_root) else {
        return true;
    };
    let wanted: u32 = rustix::process::geteuid().as_raw();
    let wanted_runtime: Option<PathBuf> = match runtime_directory {
        Some(path) => Some(canonical_or_itself(path)),
        None => None,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        if text.parse::<i32>().is_err() {
            continue;
        }
        let process: PathBuf = entry.path();
        let Ok(metadata) = fs::metadata(&process) else {
            continue;
        };
        if metadata.uid() != wanted {
            continue;
        }
        let comm: String = match fs::read_to_string(process.join("comm")) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if comm.trim() != "systemd" {
            continue;
        }
        let status: String = match fs::read_to_string(process.join("status")) {
            Ok(found) => found,
            Err(_) => continue,
        };
        let state: Option<&str> = crate::lean_proc_scan::status_field(&status, "State");
        match state {
            Some(value) if value.starts_with('Z') || value.starts_with('X') => continue,
            _ => {}
        }
        let cmdline: Vec<u8> = match fs::read(process.join("cmdline")) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if !a_user_manager_command_line(&cmdline) {
            continue;
        }
        let Some(wanted_runtime) = &wanted_runtime else {
            return true;
        };
        let environ: Vec<u8> = match fs::read(process.join("environ")) {
            Ok(found) => found,
            Err(_) => return true,
        };
        let Some(named) = runtime_directory_from_environ(&environ) else {
            return true;
        };
        let named_path: PathBuf = PathBuf::from(OsString::from_vec(named));
        if canonical_or_itself(&named_path) == *wanted_runtime {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn canonical_or_itself(path) -> PathBuf` is the path with symbolic links resolved,
/// or the path as written where it cannot be resolved.
/// Why:
/// `$XDG_RUNTIME_DIR` reaches the manager and this process through different spellings,
/// and two spellings of one directory are one runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalOrItself(path: string): string
/// ```
fn canonical_or_itself(path: &Path) -> PathBuf {
    match fs::canonicalize(path) {
        Ok(found) => return found,
        Err(_) => return path.to_path_buf(),
    }
}

/// What:
/// `fn runtime_directory_from_environ(environ) -> Option<Vec<u8>>` is the `XDG_RUNTIME_DIR` value of a `/proc/<pid>/environ`,
/// or nothing where the environment names none.
/// Why:
/// The environment is a run of NUL-terminated `NAME=value` entries,
/// and the bytes of the value are kept as they are so a path that is not text is read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeDirectoryFromEnviron(environ: Uint8Array): Uint8Array | undefined
/// ```
fn runtime_directory_from_environ(environ: &[u8]) -> Option<Vec<u8>> {
    let mut from: usize = 0;
    let mut at: usize = 0;
    while at <= environ.len() {
        if at == environ.len() || environ[at] == 0 {
            let entry: &[u8] = &environ[from..at];
            if let Some(value) = entry.strip_prefix(b"XDG_RUNTIME_DIR=") {
                return Some(value.to_vec());
            }
            from = at.saturating_add(1);
        }
        at += 1;
    }
    return None;
}

/// What:
/// `fn is_a_nul_byte(byte) -> bool` says whether a byte is the zero byte that separates the arguments of a
/// `/proc/<pid>/cmdline`.
/// Why:
/// A named function replaces the closure that would capture nothing and say nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isANulByte(byte: number): boolean
/// ```
fn is_a_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
/// `fn a_user_manager_command_line(cmdline) -> bool` says whether a `/proc/<pid>/cmdline` holds a `systemd` program asked for the
/// user manager (`--user`).
/// Why:
/// The system manager is also called `systemd` and is no user manager this process may ask,
/// so the program's own name and the `--user` argument together are what identifies the one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aUserManagerCommandLine(cmdline: Uint8Array): boolean
/// ```
fn a_user_manager_command_line(cmdline: &[u8]) -> bool {
    let mut arguments = cmdline.split(is_a_nul_byte);
    let Some(first) = arguments.next() else {
        return false;
    };
    let program = String::from_utf8_lossy(first);
    let base: Option<&str> = match Path::new(program.as_ref()).file_name() {
        Some(name) => name.to_str(),
        None => None,
    };
    if base != Some("systemd") {
        return false;
    }
    for argument in arguments {
        if argument == b"--user" {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn a_directory_is_there(path: &Path) -> bool` says whether a path is a directory of the file system.
/// Why:
/// The manager's own directory is what says a manager keeps its files there,
/// and a file at that name is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isADirectory(path: string): boolean
/// ```
fn a_directory_is_there(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(found) => return found.is_dir(),
        Err(_) => return false,
    }
}

/// What:
/// `fn a_variable_the_ask_would_see(settings, name) -> Option<OsString>` is the value of one environment variable as the program
/// an ask starts would see it,
/// and `None` where it is unset or empty.
/// Why:
/// A control plants a host with no manager by removing or replacing these variables for the ask,
/// so the read takes this process's own value,
/// lets the settings change it as the child's environment does,
/// and reads what the ask would see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aVariableTheAskWouldSee(settings: RouteSettings, name: string): string | undefined
/// ```
fn a_variable_the_ask_would_see(
    settings: &RouteSettings,
    name: &str,
) -> Option<OsString> {
    // What this process itself holds for that name, where it holds anything.
    let mut found: Option<OsString> = std::env::var_os(name);
    for (key, value) in &settings.environment {
        if key != name {
            continue;
        }
        // `value.clone().map(OsString::from)`: the settings hold a `String` and a removed one is a `None`, and this read keeps
        // the same shape as what the process holds.
        found = value.clone().map(OsString::from);
    }
    if let Some(text) = &found
        && text.is_empty()
    {
        // An empty variable names nothing, which is what the ask sees when it is empty too.
        return None;
    }
    return found;
}

/// What:
/// `fn paths_in_a_bus_address(address) -> Option<Vec<PathBuf>>` is every socket path a bus address names,
/// or `None` where one of its entries is not a socket path in the file system.
/// Why:
/// The address `systemctl --user` is given is a list of transports,
/// and only the ones that name a path can be looked for;
/// a transport that cannot be looked for must not be read as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsInABusAddress(address: string): string[] | undefined
/// ```
fn paths_in_a_bus_address(address: &OsString) -> Option<Vec<PathBuf>> {
    // `?`: an address that is not text names no socket path this read can look for.
    let text: &str = address.to_str()?;
    // The paths the address names, one for each of its entries.
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in text.split(';') {
        if entry.is_empty() {
            continue;
        }
        // `?`: an entry of another transport is no path in this file system.
        let rest: &str = entry.strip_prefix("unix:")?;
        // The path this entry names, where it names one.
        let mut named: Option<&str> = None;
        for key_and_value in rest.split(',') {
            if let Some(path) = key_and_value.strip_prefix("path=") {
                named = Some(path);
            }
        }
        // `?`: `unix:abstract=` names a socket with no path in the file system, so it cannot be looked for here.
        let path: &str = named?;
        // `?`: a bus address escapes each byte it may not write plainly as `%` and two hex digits, and this read does not undo
        // that, so a name that holds a `%` at all is one it cannot look for as written.
        // sd-bus escapes a literal `%` as `%25`, so a `%` here is always an escape and never a name's own character.
        if path.contains('%') {
            return None;
        }
        paths.push(PathBuf::from(path));
    }
    if paths.is_empty() {
        return None;
    }
    return Some(paths);
}

/// The controls of the read:
/// a host with no runtime directory and no bus address,
/// and a host whose runtime directory holds no manager socket (issue 6629).
#[cfg(test)]
#[path = "control_group_route_manager_reach_tests.rs"]
mod manager_reach_tests;
