//! What:
//!  Connection probes for the commit service's Unix socket.
//! Why:
//!  The fixture must tell an absent or refused socket from a live listener,
//!  and must report every other connection failure instead of treating it as absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { isAbsent, listening } from './service-connection-fixture.ts';
//! ```

/// Import the error number type for the two absent codes.
/// What:
///     `Errno` is rustix's typed OS error value (siblings `i32` raw number and `std::io::Error` error).
/// Why:
///     `ENOENT` and `ECONNREFUSED` are the two codes the TypeScript helper treats as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABSENT_CODES = new Set(['ENOENT', 'ECONNREFUSED']);
/// ```
use rustix::io::Errno;

/// Import standard I/O error values.
/// What:
///     `std::io::Error` carries an OS error number or a custom message (siblings `Errno` typed and `i32` raw).
/// Why:
///     A connection failure reaches this helper as a standard I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an Error with a code property
/// ```
use std::io::Error;

/// Import a borrowed path view.
/// What:
///     `Path` names the Unix socket file without owning its bytes (siblings `PathBuf` owned and `String` UTF-8 text).
/// Why:
///     The probe connects to a borrowed socket path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listening(socket: string): Promise<boolean>
/// ```
use std::path::Path;

/// Import the wrapper's errno name table.
/// What:
///     `errno_of` returns the uppercase POSIX name of a Linux error number when the wrapper lists it.
/// Why:
///     Node's error message begins `connect <CODE> <path>`,
/// and the Rust refusal keeps that prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeName = errnoName(error.errno);
/// ```
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_errno_and_reason_words_a_status_line_carries::probe_errno_names::errno_of;

/// Import the wrapper's longest socket path length and the byte reader of a path.
/// What:
///     `LONGEST_SOCKET_PATH` is the kernel address limit minus its terminator,
/// and `path_bytes` lends the path bytes.
/// Why:
///     A too-long path is refused with `EINVAL` before the runtime hides the OS error number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (Buffer.byteLength(socket) > 107) throw Object.assign(new Error(...), { code: 'EINVAL' });
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::LONGEST_SOCKET_PATH;
/// What:
///  `path_bytes` lends a path's exact bytes as the operating system sees them.
///  Its sibling `path_text` in the same module converts a path for messages.
/// Why:
///  the socket length check below compares this path's byte length with `LONGEST_SOCKET_PATH`,
///  which is what the kernel's address limit counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.byteLength(socket)
/// ```
use crate::concurrent_service_paths::path_bytes;

/// What:
///  Whether an I/O failure only says that the socket path holds nothing.
/// Why:
///  A missing file and a stale socket refuse a connection,
///  while another errno is a real failure the caller must see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAbsent(Object.assign(new Error('refused'), { code: 'ECONNREFUSED' })); // => true
/// ```
pub fn is_absent(error: &Error) -> bool {
    let raw: Option<i32> = error.raw_os_error();
    let absent: bool = raw == Some(Errno::NOENT.raw_os_error())
        || raw == Some(Errno::CONNREFUSED.raw_os_error());
    return absent;
}

/// What:
///  Format a connection failure as Node's `connect <CODE> <path>` message prefix.
/// Why:
///  Captured rejection rows pin that prefix,
///  including its errno word and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `connect ${error.code} ${socket}${peerSuffix}`
/// ```
fn connect_error_text(
    socket: &Path,
    error: &Error,
) -> String {
    let code: String = match error.raw_os_error() {
        Some(raw) => match errno_of(raw) {
            Some(name) => name.to_owned(),
            None => format!("errno {raw}"),
        },
        None => error.kind().to_string(),
    };
    return format!("connect {code} {}", socket.display());
}

/// What:
///  Whether something accepts connections on a Unix socket path.
/// Why:
///  The launch loop and lifecycle controls poll this probe to know when a service listens or has stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listening('/work/s1/service/runtime/monochromatic-git-policy-cli/service.sock');
/// ```
///
/// # Errors
///  Returns the connection error text for a failure other than `ENOENT` or `ECONNREFUSED`.
pub async fn listening(socket: &Path) -> Result<bool, String> {
    // What: `path_bytes(socket).len()` counts the exact bytes Node passes to the kernel address.
    // Why:  The runtime maps an overlong address to a plain invalid-input error without the errno word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Buffer.byteLength(socket) > 107) throw makeError('EINVAL');
    // ```
    if path_bytes(socket).len() > LONGEST_SOCKET_PATH {
        return Err(format!("connect EINVAL {}", socket.display()));
    }
    // What: `tokio::net::UnixStream::connect` asynchronously connects to the Unix socket file.
    // Why:  The fixture polls without blocking the runtime while a service starts or stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = connect(socket);
    // await once(attempt, 'connect');
    // ```
    return match tokio::net::UnixStream::connect(socket).await {
        Ok(stream) => {
            // What: `drop(stream)` closes the probe connection after the connect succeeded.
            // Why:  The TypeScript probe destroys its socket after reading the connect event.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // attempt.destroy(); return true;
            // ```
            drop(stream);
            Ok(true)
        }
        Err(error) => {
            if is_absent(&error) {
                return Ok(false);
            }
            // What: `connect_error_text` borrows the socket and error and allocates the message string.
            // Why:  Every other connection refusal must surface as a boundary error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isAbsent(error)) return false; throw error;
            // ```
            return Err(connect_error_text(socket, &error));
        }
    };
}

/// What:
///  Captured-fixture controls for absent-code checks and socket connection probes.
/// Why:
///  The connection fixture pins accepted,
///  refused and rejected paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // service-connection-fixture cases
/// ```
#[cfg(test)]
#[path = "concurrent_service_connection_tests.rs"]
mod tests;
