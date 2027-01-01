//! The freedesktop FileManager1 selection call of Linux file managers.
//!
//! What:
//!     `announce_selected_item` calls `org.freedesktop.FileManager1.ShowItems`
//!     with the file as a `file:` address and the activation token as its startup id;
//!     `file_address_of` writes that address.
//! Why:
//!     this is the usual selection call of Linux file managers outside a Flatpak sandbox.

/// Imports the OS string bytes that the address writer escapes one by one.
use std::os::unix::ffi::OsStrExt;
/// Imports the borrowed path type.
use std::path::Path;

/// Imports the bus connection the call builds.
use zbus::Connection;

/// Imports the shared failure the caller decides the fallback from.
use super::StepFailure;
/// Imports the bound and the bounded bus step.
use super::bus_step::{
    Bound,
    StepError,
    bounded,
    connect,
};

/// The bus name of the freedesktop file manager interface.
const FILE_MANAGER_NAME: &str = "org.freedesktop.FileManager1";
/// The object path of the freedesktop file manager interface.
const FILE_MANAGER_PATH: &str = "/org/freedesktop/FileManager1";
/// The interface name of the freedesktop file manager.
const FILE_MANAGER_INTERFACE: &str = "org.freedesktop.FileManager1";
/// The hexadecimal digits of one percent escape.
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// What:
///     `announce_selected_item` calls `org.freedesktop.FileManager1.ShowItems`
///     with the file as a `file:` address and the activation token as its startup id.
/// Why:
///     this is the usual selection call of Linux file managers outside the sandbox.
pub(super) fn announce_selected_item(
    path: &Path,
    activation_token: Option<&str>,
    bus: Option<&str>,
    bound: &Bound,
) -> Result<(), StepFailure> {
    let address: String = file_address_of(path);
    let startup_id: &str = activation_token.unwrap_or("");
    let method_timeout = bound.method_timeout();
    let outcome: Result<(), StepError> = bounded(bound, async move {
        let connection: Connection = connect(bus, method_timeout).await?;
        connection
            .call_method(
                Some(FILE_MANAGER_NAME),
                FILE_MANAGER_PATH,
                Some(FILE_MANAGER_INTERFACE),
                "ShowItems",
                &(vec![address], startup_id),
            )
            .await?;
        return Ok(());
    });
    return match outcome {
        Ok(()) => Ok(()),
        Err(error) => Err(error.into_failure(bound)),
    };
}

/// What:
///     `file_address_of` writes `path` as a `file://` address with every byte outside the unreserved
///     URI characters and `/` percent-escaped.
/// Why:
///     file managers read a `file:` address as UTF-8 text;
///     escaping arbitrary bytes keeps spaces,
///     commas,
///     `#`,
///     `%`,
///     quotes and non-ASCII letters exact.
pub(crate) fn file_address_of(path: &Path) -> String {
    let mut out: Vec<u8> = b"file://".to_vec();
    for byte in path.as_os_str().as_bytes() {
        let plain: bool =
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'.' | b'_' | b'~' | b'/');
        if plain {
            out.push(*byte);
            continue;
        }
        out.push(b'%');
        out.push(HEX[usize::from(*byte >> 4)]);
        out.push(HEX[usize::from(*byte & 0x0f)]);
    }
    return String::from_utf8(out).expect("a file address holds only ASCII bytes");
}
