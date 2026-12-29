//! What the kernel says about who listens at an address:
//! whether a connection was taken,
//! and whether the process that called `listen` is living,
//! gone,
//! or cannot be told.

use super::service_client_connect_within_a_bound::connect_within_for;
use super::service_server_socket_address::Bind;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECT_CEILING;
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    MemberRead,
    member_read,
};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// What the kernel says about the process that called `listen` at an address,
/// or whether a connection could be taken there at all.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddressHolder {
    /// A connection was taken and a living process listens at the address.
    Living,
    /// A connection was taken and the process that called `listen` has gone,
    /// zombie included;
    /// a child may still hold the descriptor.
    Gone,
    /// Nobody listens any more:
    /// the connection was refused or the socket file is gone.
    Nobody,
    /// No connection was taken for a reason that judges nothing:
    /// a timeout on a full queue,
    /// a refusal by permission,
    /// or another failure.
    Unknown,
    /// A connection was taken and the listener cannot be told:
    /// the kernel named no process,
    /// named zero or less,
    /// or its `/proc/<pid>/stat` could not be read.
    Untold,
}

impl AddressHolder {
    /// What:
    ///  Whether a connection was taken by a living listener or by one that cannot be told,
    ///  which is what counts as another command starting the service.
    /// Why:
    ///  A failed connect judges nothing and goes on to the start,
    ///  and a leftover child whose process is gone leaves the address to a new service.
    pub(crate) fn counts_as_another_command(self) -> bool {
        return matches!(self, AddressHolder::Living | AddressHolder::Untold);
    }
}

/// What:
///  Whether a living process holds `address`,
///  whether its process is gone,
///  or whether nobody listens there any more.
/// Why:
///  A connection to a listening socket succeeds even when its owner is dead and only a child that has not exec'd holds the descriptor.
///  `SO_PEERCRED` names the process that called `listen`,
///  and the tree's `/proc/<pid>/stat` reader tells a living process from a gone one and a zombie in one look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressHolder(address) // living | gone | nobody | unknown | untold
/// ```
pub(crate) fn address_holder(address: &Bind) -> AddressHolder {
    return address_holder_within(address, CONNECT_CEILING);
}

/// What:
///  `address_holder`,
///  taking the bound for the connection so a control can use milliseconds.
/// Why:
///  A full queue is the only state in which the connect's bound has anything to end,
///  and a control of that state waits for the given bound instead of the program's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressHolderWithin(address, 100)
/// ```
pub(crate) fn address_holder_within(
    address: &Bind,
    within: Duration,
) -> AddressHolder {
    let stream: UnixStream = match connect_within_for(address, within) {
        Ok(stream) => stream,
        Err(error) => return holder_from_connect_error(&error),
    };
    let pid: i32 = match listening_process_id(&stream) {
        Some(pid) => pid,
        None => return AddressHolder::Untold,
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
pub(crate) fn listener_state_of(
    pid: i32,
    record: MemberRead,
) -> AddressHolder {
    if pid <= 0 {
        return AddressHolder::Untold;
    }
    return match record {
        MemberRead::Found {
            ..
        } => AddressHolder::Living,
        MemberRead::Gone => AddressHolder::Gone,
        MemberRead::Unreadable => AddressHolder::Untold,
    };
}

/// The state of the process `pid` the kernel named,
/// read through the tree's reader that treats a zombie as gone.
pub(crate) fn listener_state(pid: i32) -> AddressHolder {
    if pid <= 0 {
        return AddressHolder::Untold;
    }
    return listener_state_of(pid, member_read(pid));
}

/// The process number the kernel reports on `stream` through `SO_PEERCRED`,
/// which on a connection to a listening socket is the process that called `listen`.
#[cfg(target_os = "linux")]
fn listening_process_id(stream: &UnixStream) -> Option<i32> {
    use std::os::fd::AsRawFd;
    let mut credentials: libc::ucred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length: libc::socklen_t = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: the descriptor is this live connection, `credentials` has the size given to the kernel, and `length`
    //  is written with the bytes filled in, at most that size.
    let read: libc::c_int = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            std::ptr::from_mut(&mut credentials).cast(),
            &mut length,
        )
    };
    if read != 0 {
        return None;
    }
    return Some(credentials.pid);
}

/// No kernel credential on a system whose abstract names this folder refuses too.
#[cfg(not(target_os = "linux"))]
fn listening_process_id(_stream: &UnixStream) -> Option<i32> {
    return None;
}
