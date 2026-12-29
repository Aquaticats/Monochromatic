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

use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
/// File descriptor the service manager passes the listening socket on (`SD_LISTEN_FDS_START`).
pub const INHERITED_DESCRIPTOR: i32 = 3;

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
        &mut address_held_by_a_living_process,
    );
}

/// How long a start waits for a child that inherited a killed service's listening socket to exec and close it.
/// Why this bound:
///  A killed service's child holds the listening socket only between its fork and its exec,
///  and the owner's control gives that moment three hundred milliseconds while the suite runs thirty-two tests at once.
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
///  retrying while a child of a dead process still holds its listening socket.
/// Why:
///  An abstract name and a socket file are taken as long as any process holds the listening socket,
///  and close-on-exec closes it at exec,
///  not at fork:
///  a child the killed service was just starting holds the address until its exec.
///  `SO_PEERCRED` on a connection to the socket names the process that called `listen`:
///  a living one means a running service is there and the start leaves it alone at once,
///  as before;
///  a dead one means only a leftover child holds the socket,
///  and the start tries again until the address is free or `wait` ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindWithin(address, 3_000, sleep, liveHolder) // listener, or the refusal after the bound
/// ```
pub(crate) fn bind_within(
    address: &Bind,
    wait: std::time::Duration,
    pause: &mut dyn FnMut(std::time::Duration),
    holder_state: &mut dyn FnMut(&Bind) -> Option<bool>,
) -> std::io::Result<UnixListener> {
    let mut ends_at: Option<std::time::Instant> = None;
    loop {
        match bind_once(address) {
            Ok(listener) => return Ok(listener),
            Err(error)
                if error.kind() == std::io::ErrorKind::AddrInUse
                    && !matches!(address, Bind::Inherited) =>
            {
                let living: Option<bool> = holder_state(address);
                // A living service owns the address, and a connection that names no process leaves it alone as before.
                if living != Some(false) {
                    return Err(error);
                }
                let ends: std::time::Instant = *ends_at.get_or_insert_with(|| {
                    return std::time::Instant::now() + wait;
                });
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
///  as the kernel names the process that called `listen`.
/// Why:
///  A connection to a listening socket succeeds even when its owner is dead and only a child that has not exec'd holds the descriptor.
///  `SO_PEERCRED` names the process that called `listen`,
///  and signal zero says whether that process still exists.
///  Nothing where no connection could be made or the kernel named no process,
///  which leaves the address as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addressHeldByLivingProcess(address) // true | false | undefined
/// ```
pub(crate) fn address_held_by_a_living_process(address: &Bind) -> Option<bool> {
    let stream: UnixStream = connect_to_address(address).ok()?;
    let pid: i32 = listening_process_id(&stream)?;
    return Some(process_is_alive(pid));
}

/// One connection to `address`,
/// for asking who listens there.
fn connect_to_address(address: &Bind) -> std::io::Result<UnixStream> {
    return match address {
        #[cfg(target_os = "linux")]
        Bind::Abstract(name) => {
            use std::os::linux::net::SocketAddrExt;
            let socket = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())?;
            UnixStream::connect_addr(&socket)
        }
        #[cfg(not(target_os = "linux"))]
        Bind::Abstract(_) => Err(std::io::Error::other("abstract sockets need Linux")),
        Bind::Path(path) => UnixStream::connect(path),
        Bind::Inherited => Err(std::io::Error::other(
            "an inherited socket has no address to connect to",
        )),
    };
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

/// No kernel credential on a system whose abstract names this file refuses too.
#[cfg(not(target_os = "linux"))]
fn listening_process_id(_stream: &UnixStream) -> Option<i32> {
    return None;
}

/// Whether `pid` still names a living process,
/// by signal zero,
/// which sends nothing and answers `EPERM` for a process of another account.
fn process_is_alive(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    // SAFETY: `kill` with signal zero checks a process number and touches no memory.
    let sent: libc::c_int = unsafe { libc::kill(pid, 0) };
    if sent == 0 {
        return true;
    }
    return std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM);
}

/// Whether the service manager passed this process a listening socket:
/// the variables `LISTEN_PID` and `LISTEN_FDS` of this process's environment name this process and at least one descriptor.
pub fn socket_passed_in() -> bool {
    return ensure_socket_passed_in(
        std::env::var("LISTEN_PID").ok().as_deref(),
        std::env::var("LISTEN_FDS").ok().as_deref(),
        std::process::id(),
    )
    .is_ok();
}

/// What:
///  Checks the service manager's socket-activation variables:
/// `listen_pid` must name this process (`own_pid`) and `listen_fds` must count at least one descriptor.
/// Why:
///   The descriptor the manager passes is taken over as the listening socket,
/// so a variable set for another process,
/// or a count of none,
/// must be refused instead of adopting a descriptor that was never passed to this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (listenPid !== String(ownPid) || !(Number.parseInt(listenFds ?? '0') >= 1)) { throw new Error('no socket was passed in') }
/// ```
pub(crate) fn ensure_socket_passed_in(
    listen_pid: Option<&str>,
    listen_fds: Option<&str>,
    own_pid: u32,
) -> std::io::Result<()> {
    let announced_for: bool = matches!(listen_pid, Some(pid) if pid == own_pid.to_string());
    // A count that is missing or does not parse is none.
    let count: i32 = match listen_fds {
        Some(text) => text.parse::<i32>().unwrap_or(0),
        None => 0,
    };
    if !announced_for || count < 1 {
        return Err(std::io::Error::other("no socket was passed in"));
    }
    return Ok(());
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
