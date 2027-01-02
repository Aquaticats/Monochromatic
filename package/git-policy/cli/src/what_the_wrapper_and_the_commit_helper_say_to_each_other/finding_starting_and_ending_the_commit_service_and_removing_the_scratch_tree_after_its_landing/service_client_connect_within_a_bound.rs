//! What:
//!  Connects to the commit service's address and gives up when the socket takes no connection within the bound.
//! Why:
//!   The standard library's connect waits in the kernel with no end of its own when the listening socket's queue of
//! unaccepted connections is full,
//! which is what a service that stopped accepting connections leaves behind,
//! and the owner's rule is that nothing waits for ever (`wait_ceilings.rs`,
//!  `CONNECT_CEILING`).
//! The address a service listens at is one of two shapes,
//! a file name or a Linux abstract name,
//! and both become the same address structure for the kernel,
//! so the one type here builds either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const socket = connectWithin(address); // an error when the socket takes nothing within 5 s
//! ```

use super::service_server_socket_address::Bind;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECT_CEILING;
use std::io::ErrorKind;
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    RawFd,
};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// The shortest wait the kernel is asked for,
/// so a bound that is spent still names a wait it accepts.
const SHORTEST_WAIT: Duration = Duration::from_millis(1);

/// One address of a local socket,
/// how long the connect to it is waited for,
/// and what a failure names it with.
struct Address {
    /// The address structure the kernel reads,
    /// all zero bytes where nothing is written.
    structure: libc::sockaddr_un,
    /// How many bytes of `structure` belong to the address:
    /// the family and the name,
    /// and never the whole structure,
    /// which is longer than a name.
    length: libc::socklen_t,
    /// The longest the socket may take to accept the connection.
    within: Duration,
    /// What a failure names the address with.
    named: String,
}

impl Address {
    /// A socket named by a file.
    fn path(
        path: &Path,
        within: Duration,
    ) -> std::io::Result<Self> {
        use std::os::unix::ffi::OsStrExt as _;
        return Self::named(
            path.as_os_str().as_bytes(),
            within,
            path.display().to_string(),
            false,
        );
    }

    /// A socket named by the kernel,
    /// whose name is not a file and is not ended by a zero byte.
    #[cfg(target_os = "linux")]
    fn abstract_name(
        name: &str,
        within: Duration,
    ) -> std::io::Result<Self> {
        return Self::named(
            name.as_bytes(),
            within,
            format!("{name}, a name the kernel holds rather than a file"),
            true,
        );
    }

    /// A socket whose name is `bytes`,
    /// in the structure that holds one name,
    /// which the kernel keeps rather than a file when `kernel_named` says so.
    fn named(
        bytes: &[u8],
        within: Duration,
        named: String,
        kernel_named: bool,
    ) -> std::io::Result<Self> {
        // SAFETY: `sockaddr_un` is a plain structure of integers and a byte array, for which all zero bytes are a valid value:
        //  the family says which kind of address it is, and the name is written after this.
        let mut structure: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        structure.sun_family = libc::sa_family_t::try_from(libc::AF_UNIX).unwrap_or(0);
        // A name the kernel holds starts in the second byte, and the first stays zero; a name that is a file starts in the
        //  first and the last stays zero, which is where a name of that kind ends.
        let start: usize = usize::from(kernel_named);
        let ending: usize = usize::from(!kernel_named);
        let room: usize = structure.sun_path.len().saturating_sub(start + ending);
        if bytes.len() > room {
            return Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                format!("the socket address {named} is too long for one socket address structure"),
            ));
        }
        for (slot, byte) in structure.sun_path.iter_mut().skip(start).zip(bytes.iter()) {
            *slot = libc::c_char::from_ne_bytes([*byte]);
        }
        let offset: usize = size_of::<libc::sa_family_t>();
        let length: libc::socklen_t =
            libc::socklen_t::try_from(offset + start + bytes.len() + ending).unwrap_or(0);
        return Ok(Self {
            structure,
            length,
            within,
            named,
        });
    }

    /// What:
    ///  Connects,
    /// and gives up when the socket takes nothing within the bound.
    /// Why:
    ///   A connect that waits for a queue nothing empties is the wait this file exists to bound,
    /// so the socket blocks with a send timeout that the kernel's connect keeps to,
    /// and the kernel ends that wait by itself.
    /// Asking again after a poll would keep a processor busy for the whole wait:
    /// `poll` calls a socket without a connection writable at once,
    /// measured on 2027-01-01 as 177,011 answers in half a second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// address.connect() // a connected socket, or an error naming the address
    /// ```
    fn connect(self) -> std::io::Result<UnixStream> {
        // SAFETY: `socket` takes three integers and touches no memory of this process.
        let descriptor: RawFd =
            unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
        if descriptor < 0 {
            return Err(refused(&self.named, std::io::Error::last_os_error()));
        }
        // SAFETY: the descriptor is a socket this function owns, and it is handed to the stream alone.
        let stream: UnixStream = unsafe { UnixStream::from_raw_fd(descriptor) };
        // `until` is when the wait ends.
        let until: Instant = Instant::now() + self.within;
        // `loop` repeats only after a signal, with what is left of the bound.
        loop {
            // `saturating_duration_since` answers zero once the bound is spent.
            let left: Duration = until.saturating_duration_since(Instant::now());
            // `set_write_timeout` is the send timeout, which the kernel's connect keeps to as well; it takes no zero.
            stream.set_write_timeout(Some(if self.within.is_zero() {
                SHORTEST_WAIT
            } else {
                left.max(SHORTEST_WAIT)
            }))?;
            // SAFETY: `stream` is an open socket, and the structure with its length is one address the call reads and does
            //  not write.
            let asked: libc::c_int = unsafe {
                libc::connect(
                    stream.as_raw_fd(),
                    (&raw const self.structure).cast(),
                    self.length,
                )
            };
            if asked == 0 {
                break;
            }
            let error: std::io::Error = std::io::Error::last_os_error();
            match error.raw_os_error() {
                // A second connect of a socket that is already connected says so.
                Some(libc::EISCONN) => break,
                // A zero budget is a single attempt. A ZFS retry may not wait for room in a full queue.
                _ if self.within.is_zero() => return Err(error),
                // A signal ended the wait early, and nothing is connected yet: go on with what is left.
                Some(libc::EINTR) if !left.is_zero() => continue,
                // `AGAIN` is how the kernel says that the send timeout ended the wait.
                Some(libc::EAGAIN | libc::EINTR) => {
                    return Err(std::io::Error::new(
                        ErrorKind::TimedOut,
                        format!(
                            "the socket at {} took no connection within {} ms, so nothing there is accepting connections",
                            self.named,
                            self.within.as_millis()
                        ),
                    ));
                }
                // Any other refusal is final and names the address.
                _ => return Err(refused(&self.named, error)),
            }
        }
        // `None` takes the timeout away again: how long a write may take is the caller's business.
        stream.set_write_timeout(None)?;
        return Ok(stream);
    }
}

/// What:
///  Connects to the commit service's address,
/// waiting no longer than `CONNECT_CEILING`.
/// Why:
///   A socket that takes no connection within the time a service that is working may stay silent is one nothing
/// accepts on,
/// and the wait for it must end so the command can say so:
/// the failure names the address,
/// as a connect that is refused does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connectWithin(address) // an error when the socket takes nothing within 5 s
/// ```
pub(crate) fn connect_within(address: &Bind) -> std::io::Result<UnixStream> {
    return connect_within_for(address, CONNECT_CEILING);
}

/// What:
///  `connect_within`,
///  waiting no longer than `within`.
///  Zero offers the socket one attempt and no second.
/// Why:
///   A caller whose own answer is waited for with a shorter bound (a status command) connects within that bound,
/// and a control gives a bound of milliseconds so it ends in seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connectWithinFor(address, 200) // a control's bound
/// ```
pub(crate) fn connect_within_for(
    address: &Bind,
    within: Duration,
) -> std::io::Result<UnixStream> {
    let addressed: Address = match address {
        #[cfg(target_os = "linux")]
        Bind::Abstract(name) => Address::abstract_name(name, within)?,
        #[cfg(not(target_os = "linux"))]
        Bind::Abstract(_) => return Err(std::io::Error::other("abstract sockets need Linux")),
        Bind::Path(path) => Address::path(path, within)?,
        Bind::Inherited => {
            return Err(std::io::Error::other(
                "a client does not inherit the socket",
            ));
        }
    };
    return addressed.connect();
}

/// The error a refused connect ends with,
/// naming the address the service was looked for at.
fn refused(
    named: &str,
    error: std::io::Error,
) -> std::io::Error {
    return std::io::Error::new(
        error.kind(),
        format!("the socket at {named} refused the connection: {error}"),
    );
}

/// Controls of the bound stay out of the release executable.
#[cfg(test)]
#[path = "service_client_connect_within_a_bound_tests.rs"]
mod tests;
