//! What:
//!  Gets the listening socket of the commit service:
//! the one the service manager passed in,
//! or a socket bound at a path.
//! Why:
//!  `serve` needs a listener before it can accept;
//! where it comes from depends on how the service was started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listener = bind(path ?? inheritedDescriptor);
//! ```

use super::service_server_inherited_socket::{
    INHERITED_DESCRIPTOR,
    ensure_socket_passed_in,
};
use super::service_server_socket_descriptor::{
    close_descriptor,
    listening_process_id,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECT_CEILING;
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    MemberRead,
    member_read,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
/// Where the listening socket comes from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Bind {
    /// A Linux abstract name:
    /// one binder at a time,
    /// gone with the process,
    /// no file to go stale.
    Abstract(String),
    /// A path in a private directory,
    /// for platforms without abstract names.
    Path(std::path::PathBuf),
    /// The socket the service manager opened and passed in.
    Inherited,
}

/// What:
///  The address a service is asked at,
/// as the text a person can act on.
/// Why:
///  A notice and a failure name the address,
/// which is the one fact that tells two worktrees' services apart;
/// an abstract name has no path a person can look at,
/// so it is said to be a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressText({ path: '/run/user/1000/monochromatic-git-policy-cli/abc.sock' }) // that path
/// ```
pub fn address_text(address: &Bind) -> String {
    return match address {
        Bind::Abstract(name) => format!("the name {name}"),
        Bind::Path(path) => path.display().to_string(),
        Bind::Inherited => String::from("the one this service was started with"),
    };
}

/// What:
///  Opens the listening socket.
/// Why:
///   Socket activation hands over a bound socket,
/// which is the normal way;
/// the others serve tests and development runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = bind(address)
/// ```
pub fn bind(address: &Bind) -> std::io::Result<UnixListener> {
    return bind_within(
        address,
        LISTENER_LEFT_OVER_WAIT,
        &mut pause_between_listener_binds,
        &mut address_holder,
    );
}

/// How long a start waits for a child that inherited a killed service's listening socket to exec and close it.
/// Why this bound:
///  A killed service's child holds the listening socket only between its fork and its exec,
///  and a control gives that moment three hundred milliseconds while the suite runs thirty-two tests at once.
///  Three seconds is ten times that moment and stays below the client's `START_WAIT` (ten seconds),
///  so a service that never gets the address reports `cannot listen` before the client's own wait ends.
pub(crate) const LISTENER_LEFT_OVER_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// How long a start pauses between two binds of an address a dead process's child still holds.
/// Why:
///  One look is two cheap system calls,
/// and a pause keeps the tries from spinning a processor of a busy host
///  while leaving fifty tries under `LISTENER_LEFT_OVER_WAIT`.
pub(crate) const LISTENER_LEFT_OVER_PAUSE: std::time::Duration =
    std::time::Duration::from_millis(60);

/// What the kernel says about the process that called `listen` at an address,
/// or whether anything listens there any more.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddressHolder {
    /// A living process listens at the address.
    Living,
    /// The process that called `listen` has gone,
    /// zombie included;
    /// a child may still hold the descriptor.
    Gone,
    /// Nobody listens any more:
    /// the connection was refused or the socket file is gone.
    Nobody,
    /// It cannot be told:
    /// a process of another namespace names zero,
    /// or a read failed.
    Unknown,
}

/// The wait between two binds,
/// run on the process's runtime so no worker blocks on a clock.
fn pause_between_listener_binds(pause: std::time::Duration) {
    let _slept = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
        tokio::time::sleep(pause).await;
        return ();
    });
}

/// What:
///  Binds `address`,
///  retrying while a child of a dead process still holds its listening socket or the address just became free.
/// Why:
///  An abstract name and a socket file are taken as long as any process holds the listening socket,
///  and close-on-exec closes it at exec,
///  not at fork:
///  a child the killed service was just starting holds the address until its exec.
///  `SO_PEERCRED` on a connection to the socket names the process that called `listen`:
///  a living one means a running service is there and the start leaves it alone at once;
///  a gone one or an address that freed between the bind and the look means the start can try again;
///  one that cannot be told leaves the address alone as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindWithin(address, 3_000, sleep, holderState) // listener, or the refusal after the bound
/// ```
pub(crate) fn bind_within(
    address: &Bind,
    wait: std::time::Duration,
    pause: &mut dyn FnMut(std::time::Duration),
    holder_state: &mut dyn FnMut(&Bind) -> AddressHolder,
) -> std::io::Result<UnixListener> {
    let mut ends_at: Option<std::time::Instant> = None;
    loop {
        match bind_once(address) {
            Ok(listener) => return Ok(listener),
            Err(error)
                if error.kind() == std::io::ErrorKind::AddrInUse
                    && !matches!(address, Bind::Inherited) =>
            {
                let holder: AddressHolder = holder_state(address);
                match holder {
                    AddressHolder::Living | AddressHolder::Unknown => return Err(error),
                    AddressHolder::Gone | AddressHolder::Nobody => {}
                }
                let ends: std::time::Instant =
                    *ends_at.get_or_insert(std::time::Instant::now() + wait);
                let now: std::time::Instant = std::time::Instant::now();
                if now >= ends {
                    return Err(error);
                }
                pause(LISTENER_LEFT_OVER_PAUSE.min(ends.saturating_duration_since(now)));
            }
            Err(error) => return Err(error),
        }
    }
}

/// One bind of `address`,
/// with the stale-socket-file takeover a path has.
fn bind_once(address: &Bind) -> std::io::Result<UnixListener> {
    let listener: UnixListener = match address {
        #[cfg(target_os = "linux")]
        Bind::Abstract(name) => {
            use std::os::linux::net::SocketAddrExt;
            let socket = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())?;
            UnixListener::bind_addr(&socket)?
        }
        #[cfg(not(target_os = "linux"))]
        Bind::Abstract(_) => return Err(std::io::Error::other("abstract sockets need Linux")),
        Bind::Path(path) => bind_path(path)?,
        Bind::Inherited => {
            use std::os::fd::FromRawFd;
            ensure_socket_passed_in(
                std::env::var("LISTEN_PID").ok().as_deref(),
                std::env::var("LISTEN_FDS").ok().as_deref(),
                std::process::id(),
            )?;
            // SAFETY: the manager passed this descriptor to this process and nothing else in the process owns it.
            unsafe { UnixListener::from_raw_fd(INHERITED_DESCRIPTOR) }
        }
    };
    return Ok(listener);
}

/// What:
///  Whether a living process holds `address`,
///  whether its process is gone,
///  or whether nobody listens there any more.
/// Why:
///  A connection to a listening socket succeeds even when its owner is dead and only a child that has not exec'd holds the descriptor.
///  `SO_PEERCRED` names the process that called `listen`,
///  and the tree's `/proc/<pid>/stat` reader tells a living process from a gone one and a zombie in one look.
///  The bounded connect is made here rather than calling `service_client_connect_within_a_bound`,
///  because that file stands in `reaching_the_service_of_a_worktree`,
///  which already uses this folder,
///  and `rust/folder-uses-links` refuses a folder loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressHolder(address) // living | gone | nobody | unknown
/// ```
pub(crate) fn address_holder(address: &Bind) -> AddressHolder {
    let stream: UnixStream = match connect_to_address(address) {
        Ok(stream) => stream,
        Err(error) => return holder_from_connect_error(&error),
    };
    let pid: i32 = match listening_process_id(&stream) {
        Some(pid) => pid,
        None => return AddressHolder::Unknown,
    };
    return listener_state(pid);
}

/// What a failed connection to an address says about who listens there.
fn holder_from_connect_error(error: &std::io::Error) -> AddressHolder {
    let nobody: bool = matches!(
        error.kind(),
        std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
    ) || matches!(
        error.raw_os_error(),
        Some(libc::ECONNREFUSED | libc::ENOENT)
    );
    return if nobody {
        AddressHolder::Nobody
    } else {
        AddressHolder::Unknown
    };
}

/// What a process number and its `/proc/<pid>/stat` read say about the listener.
/// A zero or negative number names another process namespace and is never read as gone.
fn listener_state_of(
    pid: i32,
    record: MemberRead,
) -> AddressHolder {
    if pid <= 0 {
        return AddressHolder::Unknown;
    }
    return match record {
        MemberRead::Found {
            ..
        } => AddressHolder::Living,
        MemberRead::Gone => AddressHolder::Gone,
        MemberRead::Unreadable => AddressHolder::Unknown,
    };
}

/// The state of the process `pid` the kernel named,
/// read through the tree's reader that treats a zombie as gone.
fn listener_state(pid: i32) -> AddressHolder {
    if pid <= 0 {
        return AddressHolder::Unknown;
    }
    return listener_state_of(pid, member_read(pid));
}

/// One bounded connection to `address`,
/// for asking who listens there.
fn connect_to_address(address: &Bind) -> std::io::Result<UnixStream> {
    let (structure, length): (libc::sockaddr_un, libc::socklen_t) = socket_address_of(address)?;
    // SAFETY: `socket` takes three integers and touches no memory of this process.
    let descriptor: std::os::fd::RawFd = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            0,
        )
    };
    if descriptor < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let deadline: std::time::Instant = std::time::Instant::now() + CONNECT_CEILING;
    loop {
        // SAFETY: the descriptor is this live socket, and the structure with its length is one address the call reads.
        let asked: libc::c_int =
            unsafe { libc::connect(descriptor, (&raw const structure).cast(), length) };
        if asked == 0 {
            // SAFETY: this descriptor was made here and is handed to the stream alone.
            return Ok(unsafe { std::os::fd::FromRawFd::from_raw_fd(descriptor) });
        }
        let error: std::io::Error = std::io::Error::last_os_error();
        match error.raw_os_error() {
            Some(libc::EISCONN) => {
                // SAFETY: as above.
                return Ok(unsafe { std::os::fd::FromRawFd::from_raw_fd(descriptor) });
            }
            Some(libc::EAGAIN | libc::EINPROGRESS | libc::EALREADY | libc::EINTR) => {}
            _ => {
                close_descriptor(descriptor);
                return Err(error);
            }
        }
        let left: std::time::Duration =
            deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            close_descriptor(descriptor);
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "the socket at {} took no connection within {} ms",
                    address_text(address),
                    CONNECT_CEILING.as_millis()
                ),
            ));
        }
        let milliseconds: libc::c_int =
            libc::c_int::try_from(left.as_millis().max(1)).unwrap_or(libc::c_int::MAX);
        let mut waiting: libc::pollfd = libc::pollfd {
            fd: descriptor,
            events: libc::POLLOUT,
            revents: 0,
        };
        // SAFETY: `waiting` is one valid pollfd for the call, which reads and writes only that.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut waiting, 1, milliseconds) };
        if ready < 0 {
            let failed: std::io::Error = std::io::Error::last_os_error();
            if failed.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            close_descriptor(descriptor);
            return Err(failed);
        }
    }
}

/// The socket address structure `address` names,
/// and how many bytes of it belong to the name.
fn socket_address_of(address: &Bind) -> std::io::Result<(libc::sockaddr_un, libc::socklen_t)> {
    let (bytes, kernel_named): (&[u8], bool) = match address {
        #[cfg(target_os = "linux")]
        Bind::Abstract(name) => (name.as_bytes(), true),
        #[cfg(not(target_os = "linux"))]
        Bind::Abstract(_) => return Err(std::io::Error::other("abstract sockets need Linux")),
        Bind::Path(path) => {
            use std::os::unix::ffi::OsStrExt as _;
            (path.as_os_str().as_bytes(), false)
        }
        Bind::Inherited => {
            return Err(std::io::Error::other(
                "an inherited socket has no address to connect to",
            ));
        }
    };
    // SAFETY: `sockaddr_un` is a plain structure of integers and bytes, for which all zero bytes are valid.
    let mut structure: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    structure.sun_family = libc::sa_family_t::try_from(libc::AF_UNIX).unwrap_or(0);
    let start: usize = usize::from(kernel_named);
    let ending: usize = usize::from(!kernel_named);
    let room: usize = structure.sun_path.len().saturating_sub(start + ending);
    if bytes.len() > room {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("the socket address {} is too long", address_text(address)),
        ));
    }
    for (slot, byte) in structure.sun_path.iter_mut().skip(start).zip(bytes.iter()) {
        *slot = libc::c_char::try_from(*byte).unwrap_or(0);
    }
    let offset: usize = std::mem::size_of::<libc::sa_family_t>();
    let length: libc::socklen_t =
        libc::socklen_t::try_from(offset + start + bytes.len() + ending).unwrap_or(0);
    return Ok((structure, length));
}

/// What:
///  Binds a socket file,
///  taking over one that no service listens on,
///  and makes the three system calls of that takeover one process's at a time.
/// Why:
///   A service that was killed leaves its socket file behind,
///  and the next bind of the same path then fails with "Address already in use" although nothing answers there.
///  Only a socket that refuses a connection is replaced:
///  one that answers belongs to a running service,
///  and any other file is the person's.
///  Two services that meet one stale file both ask,
///  both are refused,
///  and both unlink and bind:
///  the second unlink removes the first's live socket,
///  and one worktree is left with two live services,
///  the second of them listening on a name no path holds,
///  which the review of `76a08c9fac`,
///  finding 3,
///  reproduced.
///  The claim the kernel grants one process at a time (`service_address_takeover_claim.rs`) is what makes the probe,
///  the unlink and the bind one step,
///  and asking again under it keeps a refusal that another taker acted on from being acted on here as well.
///  A process that finds the claim held leaves the address alone:
///  the holder is binding a server there now,
///  and this one would only unlink it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return listen(path) } catch (inUse) { const claim = tryClaim(path); if (!claim.held) throw inUse; if (!refusesConnections(path)) throw inUse; unlink(path); return listen(path) }
/// ```
pub(crate) fn bind_path(path: &std::path::Path) -> std::io::Result<UnixListener> {
    // What: The bind with no call between its probe and its unlink, which is the ordinary takeover.
    // Why:  A control needs a hold point there and no caller does, so the seam is named in one place and every
    //       release call comes through this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bindPathSeamed(path, () => {});
    // ```
    return bind_path_seamed(path, &mut do_nothing);
}

/// The call a takeover makes between its probe and its unlink:
/// none.
fn do_nothing() {}

/// What:
///  `bind_path` with a call between the refusal and the unlink,
///  where a control may let another server act.
/// Why:
///   A control holds one server there and shows that the other leaves the address alone,
///  which no running program can put a hold point inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindPathSeamed(path, afterTheProbe) // the same answer as bindPath, with afterTheProbe() before the unlink
/// ```
pub(crate) fn bind_path_seamed(
    path: &std::path::Path,
    after_the_probe: &mut dyn FnMut(),
) -> std::io::Result<UnixListener> {
    use std::os::unix::fs::FileTypeExt;
    // What: The failure this call answers with when it takes nothing over, which is the bind's own refusal.
    // Why:  Only a file that is already at the path reaches the steps below, and a caller that takes nothing over
    //       reads the refusal its own bind made.
    let first: std::io::Error = match UnixListener::bind(path) {
        Ok(listener) => return Ok(listener),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => error,
        Err(error) => return Err(error),
    };
    // What: The claim on this address, held until this call's own takeover ends.
    // Why:  Two servers that both take one stale address over are the defect the claim exists for.
    let _claim: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::AddressTakeoverClaim =
        match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::claim(path) {
            Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::Held(held)) => held,
            // What: Another process is taking this address over right now, so this one takes nothing.
            // Why:  It is mid-takeover: it has asked, and it will unlink and bind. Unlinking now would remove the
            //       socket it binds.
            Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::AnotherProcessTakesOver) => {
                return Err(first);
            }
            // What: A claim that could not be made is no takeover.
            // Why:  The address stays as it is, and the caller's own wait covers a start that could not take it
            //       over.
            Err(_cannot_claim) => return Err(first),
        };
    // What: Whether the path names a socket file at all.
    // Why:  Only a socket is taken over, and any other file is the person's.
    let is_socket: bool = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta.file_type().is_socket(),
        Err(_missing) => false,
    };
    // What: Whether the kernel refuses a connection to the address, which is the only proof that no process holds
    //       it.
    // Why:  A socket that accepts belongs to a running service, whatever it says or does not say.
    let refused: bool = matches!(UnixStream::connect(path), Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused);
    if !is_socket || !refused {
        return Err(first);
    }
    // The hold point a control takes a takeover at, before the address's file goes.
    after_the_probe();
    // What: Remove the stale socket file and bind this service's own.
    // Why:  The file is the one thing keeping the bind from succeeding, and the claim held above is what makes
    //       these two calls with the probe before them one process's at a time.
    std::fs::remove_file(path)?;
    return UnixListener::bind(path);
}

/// Controls of the address text stay out of the release executable.
#[cfg(test)]
#[path = "service_server_socket_binding_tests.rs"]
mod tests;
