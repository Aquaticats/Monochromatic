//! The address of a program's server on Unix:
//! an abstract socket name on Linux and a socket file in a private folder on macOS.

/// The one-call form of the fingerprint.
/// What:
///     `Digest` gives `Sha256` its `digest` function.
/// Why:
///     The whole input is at hand,
/// so one call does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
use sha2::Digest;
/// A fingerprint of bytes.
/// What:
///     `Sha256` turns bytes into 32 bytes that differ for different input.
/// Why:
///     A program's name and the account's folder become a short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Sha256;
/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Building an address or reading the runtime folder can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Make an abstract socket address.
/// What:
///     `SocketAddrExt` gives the Linux address `from_abstract_name`.
/// Why:
///     The server's address on Linux is such a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
#[cfg(target_os = "linux")]
use std::os::linux::net::SocketAddrExt;
/// The operating system's text as bytes.
/// What:
///     `OsStrExt` gives the bytes of a path.
/// Why:
///     The account's folder is folded into the fingerprint as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStrExt;
/// Set a new folder's permission bits.
/// What:
///     `DirBuilderExt` adds `mode` to making a folder on Unix.
/// Why:
///     On macOS the account's private folder must be readable by its owner alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
#[cfg(target_os = "macos")]
use std::os::unix::fs::DirBuilderExt;
/// The address of a Unix socket.
/// What:
///     `SocketAddr` here is the address of a socket on this machine.
/// Why:
///     On Linux the abstract name is such an address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `type Address = string`.
/// ```
#[cfg(target_os = "linux")]
use std::os::unix::net::SocketAddr;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The folder the address is made from is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns.
/// Why:
///     The runtime folder is read from the environment and handed to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     The start of a socket's readable part.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     It separates a connection's socket from any other program's,
///     and the fingerprint keeps the name under the Linux limit of 107 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_START = 'monochromatic-';
/// ```
const NAME_START: &str = "monochromatic-";

/// What:
///     Where the server listens and the client connects.
///     `struct` wraps the platform's address in a type of its own,
///     whose inside other files cannot reach.
/// Why:
///     Other files hold and pass an address without knowing what it is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Address = { readonly name: string };
/// ```
#[derive(Clone)]
pub struct Address(
    /// The platform's own address:
    /// an abstract name on Linux,
    /// a file path on macOS.
    pub(crate) Bind,
);

/// What:
///     The platform's own address.
///     The Linux variant wraps a kernel abstract name;
///     every Unix has the variant that wraps a path,
///     because macOS uses it and Linux covers its code with tests.
/// Why:
///     Each system's socket call takes its own shape,
///     and the path code is the same on every Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bind = { kind: 'abstract', addr: SocketAddr } | { kind: 'path', path: string };
/// ```
#[derive(Clone)]
pub(crate) enum Bind {
    /// Linux's kernel-held abstract name.
    #[cfg(target_os = "linux")]
    Abstract(
        /// The kernel address the socket binds to.
        SocketAddr,
    ),
    /// A socket file path,
    /// used on macOS and by the tests of every Unix.
    Path(
        /// The socket file's path in the account's private folder.
        PathBuf,
    ),
}

/// What:
///     A short hexadecimal fingerprint of `program_name` and `folder`.
/// Why:
///     A program and the account's folder make one address,
///     and different programs or accounts never meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fingerprint = (program: string, folder: string) =>
///   createHash('sha256').update(`${program}\0${folder}`).digest('hex');
/// ```
fn fingerprint(
    program_name: &str,
    folder: &Path,
) -> String {
    // `Sha256::new()` starts a running fingerprint; `.update` feeds it bytes in order.
    let mut hasher = Sha256::new();
    hasher.update(program_name.as_bytes());
    hasher.update([0]);
    hasher.update(folder.as_os_str().as_bytes());
    // `.finalize()` answers the 32 bytes; each is written as two hexadecimal digits.
    let digest = hasher.finalize();
    let mut text = String::new();
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    return text;
}

/// What:
///     The address of `program_name`'s server in `folder`.
///     `&Path` is a path lent to read.
/// Why:
///     The caller names the program and the account's private folder;
///     both sides build the same address from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_for(programName: string, folder: string): Address;
/// ```
pub fn address_for(
    program_name: &str,
    folder: &Path,
) -> io::Result<Address> {
    // What: `.as_os_str().as_bytes()` views the path as bytes before it is folded into the fingerprint.
    // Why:  A path need not be UTF-8.
    let hash = fingerprint(program_name, folder);
    // What: On Linux the whole name goes into an abstract address; `?` returns at once when it fails.
    // Why:  The name lives in the kernel and leaves no file.
    #[cfg(target_os = "linux")]
    {
        // What: `let mut name = ... .to_owned()` copies the fixed start into text that can grow.
        // Why:  The fingerprint is appended to it.
        let mut name: String = NAME_START.to_owned();
        name.push_str(&hash);
        // What: `SocketAddr::from_abstract_name` builds a name that is no file; `Ok(...)` wraps the success.
        // Why:  This is the address.
        return Ok(Address(Bind::Abstract(SocketAddr::from_abstract_name(
            name.as_bytes(),
        )?)));
    }
    // What: On macOS the name is a file in the folder; half the fingerprint keeps the path short.
    // Why:  A socket path has a small byte limit.
    #[cfg(target_os = "macos")]
    {
        // `.get(..32)` is the first 32 hexadecimal digits; `.unwrap_or(&hash)` keeps the whole text if shorter.
        let short = hash.get(..32).unwrap_or(&hash);
        // `folder.join(...)` appends the socket file's name; `Ok(...)` wraps the success.
        return Ok(Address(Bind::Path(folder.join(format!("m-{short}.sock")))));
    }
}

/// What:
///     The failure for a runtime folder that is not set to a full path.
/// Why:
///     A relative folder would name a different place in every current folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noRuntimeFolder = () => new Error('XDG_RUNTIME_DIR is not set to a full path');
/// ```
/// What:
///     The failure for a runtime folder that is not set to a full path.
/// Why:
///     A relative folder is refused with the variable's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noRuntimeFolder = () => new Error('XDG_RUNTIME_DIR is not set to a full path');
/// ```
fn no_runtime_folder() -> io::Error {
    // `NotFound` says the folder is missing; `io::Error::new` builds the failure with its words.
    return io::Error::new(
        io::ErrorKind::NotFound,
        "XDG_RUNTIME_DIR is not set to a full path",
    );
}

/// What:
///     The failure for a macOS account with neither runtime folder nor home.
/// Why:
///     Without either there is no private folder to hold the socket file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noHome = () => new Error('neither XDG_RUNTIME_DIR nor HOME is set');
/// ```
#[cfg(target_os = "macos")]
fn no_home_folder() -> io::Error {
    // `NotFound` says the folder is missing; the words name both variables.
    return io::Error::new(
        io::ErrorKind::NotFound,
        "neither XDG_RUNTIME_DIR nor HOME is set",
    );
}

/// What:
///     The folder the login keeps its private temporary files in,
///     read from `XDG_RUNTIME_DIR`.
///     `io::Result<PathBuf>` is "the path,
///     or why there is none".
/// Why:
///     The address is made from it,
///     and so is the path of a display named without its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runtimeFolder(): string; // throws when there is none
/// ```
pub fn runtime_folder() -> io::Result<PathBuf> {
    // What: `std::env::var_os` reads one variable as "a value or nothing"; the match keeps only a full path.
    // Why:  A relative folder would name a different place in every current folder.
    let named: Option<PathBuf> = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(value) => {
            let path = PathBuf::from(value);
            if path.is_absolute() { Some(path) } else { None }
        }
        None => None,
    };
    // What: On Linux the variable is the folder; `.ok_or_else(no_runtime_folder)` turns "nothing" into the failure.
    // Why:  Without it there is no address.
    #[cfg(target_os = "linux")]
    {
        return named.ok_or_else(no_runtime_folder);
    }
    // What: On macOS a login usually has no such variable, so a private folder under its home takes its place,
    //       made readable by its owner alone (`0o700`).
    // Why:  A socket file must stand in a folder only this account can enter.
    #[cfg(target_os = "macos")]
    {
        if let Some(folder) = named {
            return Ok(folder);
        }
        // `HOME` is the account's home folder.
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(no_home_folder)?;
        // `.join(...)` names the private folder inside the home folder.
        let folder = home.join("Library/Caches/monochromatic-connection");
        // `DirBuilder` makes a folder; `.recursive(true)` accepts one already there and `.mode(0o700)` closes it to
        // other accounts before `.create(&folder)?` makes it.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        return Ok(folder);
    }
}

/// What:
///     The address of `program_name`'s server for this login.
/// Why:
///     The server and the client ask for it without naming what it is made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_of_this_login(programName: string): Address;
/// ```
pub fn address_of_this_login(program_name: &str) -> io::Result<Address> {
    // `&runtime_folder()?` lends the folder and returns at once when there is none.
    return address_for(program_name, &runtime_folder()?);
}
