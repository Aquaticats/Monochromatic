//! Descriptor helpers of the listening-socket look:
//! the process number the kernel reports for a connection's listener,
//! and closing a descriptor that is not handed on.

use std::os::unix::net::UnixStream;

/// Closes a descriptor this file owned and did not hand on.
pub(crate) fn close_descriptor(descriptor: std::os::fd::RawFd) {
    // SAFETY: `close` takes one descriptor and touches no memory of this process.
    let _closed = unsafe { libc::close(descriptor) };
}

/// The process number the kernel reports on `stream` through `SO_PEERCRED`,
/// which on a connection to a listening socket is the process that called `listen`.
#[cfg(target_os = "linux")]
pub(crate) fn listening_process_id(stream: &UnixStream) -> Option<i32> {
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

/// No kernel credential on a system whose abstract names this file refuses too.
#[cfg(not(target_os = "linux"))]
pub(crate) fn listening_process_id(_stream: &UnixStream) -> Option<i32> {
    return None;
}
