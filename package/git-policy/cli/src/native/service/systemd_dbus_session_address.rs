//! What:
//!  Where the session bus of this user listens:
//! the `unix:path=` entry of the address variable,
//! and the `bus` of a runtime directory when the address names no usable path.
//! Why:
//!  The client connects to a socket (`systemd_dbus.rs`),
//! and the wrapper must find it without a program of its own,
//! so one function reads the address the session gives it.
//! A path with escapes in it is not guessed at:
//! the fallback to the runtime directory is the answer the caller can trust.
//! The same file tells the machine's own system manager's socket from the session bus's,
//! and it tells it by every name that leads to that socket and not by one spelling:
//! `/var/run` is a link to `/run` here,
//! so `/var/run/dbus/system_bus_socket` names the same socket as `/run/dbus/system_bus_socket`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! sessionBusPath(address, runtimeDir) // '/run/user/1000/bus'
//! theSameSocket('/var/run/dbus/system_bus_socket', '/run/dbus/system_bus_socket') // true
//! ```

/// What:
///  `MetadataExt` adds the kernel's own record of which file a name reaches:
///  the device it stands on (`dev()`) and the number it has there (`ino()`).
///  The siblings a reader might expect are `std::fs::Metadata`'s portable methods,
///  `len()`, `is_file()` and `modified()`,
///  which say nothing about which file it is.
/// Why:
///  Two names on one file are one place only if they reach the same file,
///  and the pair `dev()` and `ino()` is the kernel's answer to that question,
///  where two resolved spellings are the file system's answer to a narrower one.
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// What:
///  The socket the machine's system manager answers on,
///  by the name this machine gives it.
/// Why:
///  The wrapper asks only the account's own session manager,
///  and a socket read from an address variable nothing checks could name this one;
///  the two are told apart by the names that lead the file system to this socket
///  (`the_same_socket`),
///  and this constant is the name of last resort,
///  which a machine whose socket is not there can still be refused by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SYSTEM_BUS_SOCKET = '/run/dbus/system_bus_socket';
/// ```
pub(crate) const THE_SYSTEM_BUS_SOCKET: &str = "/run/dbus/system_bus_socket";

/// What:
///  Whether one socket is the system manager's and not this session's.
/// Why:
///  A stop or a stop request sent there asks the system manager,
///  which a person's command never does:
///  it is the account's unit that a worktree's stop is about,
///  and a name the system manager does not hold would be asked of it for nothing
///  (the alpha.58 read's finding 15).
///  It answers for every name of that socket and not for one spelling,
///  because the address it is asked about comes from an address variable
///  and `/var/run/dbus/system_bus_socket` reaches the very socket
///  `/run/dbus/system_bus_socket` names (issue 6813).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheSystemBus = (socket) => theSameSocket(socket, THE_SYSTEM_BUS_SOCKET);
/// ```
pub(crate) fn is_the_system_bus(socket: &Path) -> bool {
    return the_same_socket(socket, Path::new(THE_SYSTEM_BUS_SOCKET));
}

/// What:
///  Whether two names on the file system lead to one and the same socket.
/// Why:
///  The guard that keeps a stop away from the machine's system manager
///  decides it in this one comparison and nowhere else,
///  and a spelling of the same place must answer as that place:
///  `/var/run` is a link to `/run` on this machine,
///  a `..` part names the folder before it,
///  and a link made anywhere leads to what it points at.
///  The file system decides which names are one place,
///  and never the two texts
///  (`SPEC.md`, "the file system decides that question and never the two texts";
///  issue 6813).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSameSocket = (named: string, socket: string) =>
///   named === socket ||
///   realpathOf(named) === realpathOf(socket) ||
///   (devAndIno(named) === devAndIno(socket));
/// ```
pub(crate) fn the_same_socket(
    named: &Path,
    socket: &Path,
) -> bool {
    // What: the machine's own name for the socket, answered without the file system being asked.
    // Why: it is the name the constant holds,
    //  and a machine whose socket is not there must still be refused by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named === socket) return true;
    // ```
    if named == socket {
        return true;
    }
    // What: `std::fs::canonicalize(name)` answers where a name leads with every link and every `..` part
    //  read by the file system, as an owned `PathBuf`; `.ok()` turns the `Result` into an `Option`,
    //  dropping the error value.
    // Why: the two places are what is compared,
    //  and a name the file system cannot answer for must not read as the same place;
    //  `Option` says that where a dropped error says nothing to the reader.
    // Gotcha: `.ok()` throws away which error it was;
    //  here every refusal means one thing, "no place proved".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namedPlace: string | undefined = realpathOrUndefined(named);
    // ```
    let named_place: Option<std::path::PathBuf> = std::fs::canonicalize(named).ok();
    let socket_place: Option<std::path::PathBuf> = std::fs::canonicalize(socket).ok();
    // What: both answers present, and the same place.
    // Why: one name the file system cannot resolve leaves the question to the next comparison.
    if let (Some(named_here), Some(socket_here)) = (named_place, socket_place)
        && named_here == socket_here
    {
        return true;
    }
    // What: `std::fs::metadata(name)` answers the kernel's record of the file a name reaches,
    //  following any link, and `Ok` here means the kernel answered.
    // Why: two names that reach one file are one place even where no link leads from one name to the other
    //  and no resolved spelling matches,
    //  which is one file with two names;
    //  a name the kernel cannot answer for proves nothing.
    if let (Ok(named_file), Ok(socket_file)) =
        (std::fs::metadata(named), std::fs::metadata(socket))
    {
        return named_file.dev() == socket_file.dev() && named_file.ino() == socket_file.ino();
    }
    return false;
}

/// What:
///  The default session bus socket inside a runtime directory:
/// `bus` there.
/// Why:
///  `session_bus_path` falls back to it when the address variable names no usable path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const busInDirectory = (directory: string) => path.join(directory, 'bus');
/// ```
fn bus_in_directory(directory: &Path) -> std::path::PathBuf {
    return directory.join("bus");
}

/// the `unix:path=` entry of the address variable,
/// else `$XDG_RUNTIME_DIR/bus`.
pub fn session_bus_path(
    address: Option<&str>,
    runtime_dir: Option<&Path>,
) -> Option<std::path::PathBuf> {
    // The first `unix:` entry that names a usable `path=` option wins; an entry that does not is skipped.
    let mut from_address: Option<std::path::PathBuf> = None;
    if let Some(list) = address {
        for entry in list.split(';') {
            let Some(rest) = entry.strip_prefix("unix:") else {
                continue;
            };
            let mut named: Option<&str> = None;
            for option in rest.split(',') {
                if let Some(found) = option.strip_prefix("path=") {
                    named = Some(found);
                    break;
                }
            }
            let Some(path) = named else {
                continue;
            };
            // Escapes (`%xx`) in a path are not read; a path that uses them falls back to the default location.
            if path.contains('%') || path.is_empty() {
                continue;
            }
            from_address = Some(std::path::PathBuf::from(path));
            break;
        }
    }
    // What: an address that names the system manager's socket is no session bus, so there is no route.
    // Why:  this function answers where the session manager listens,
    //  and a socket read from an address variable nothing checks could name the system manager's
    //  (the alpha.58 read's finding 15).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (from_address !== undefined && isTheSystemBus(from_address)) return undefined;
    // ```
    if let Some(named) = &from_address
        && is_the_system_bus(named.as_path())
    {
        return None;
    }
    if from_address.is_some() {
        return from_address;
    }
    return runtime_dir.map(bus_in_directory);
}
