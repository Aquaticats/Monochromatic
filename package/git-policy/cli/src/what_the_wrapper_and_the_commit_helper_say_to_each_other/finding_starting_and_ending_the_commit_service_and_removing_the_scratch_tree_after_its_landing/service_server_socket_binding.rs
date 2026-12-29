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
use super::service_server_socket_address::Bind;
use super::service_server_socket_who_listens::{
    AddressHolder,
    address_holder,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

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
///  and a control of this holds the socket while its child sleeps and then lets go.
///  The wait spans that moment with room for every other test of a busy suite and stays below the client's
///  `START_WAIT`,
///  so a service that never gets the address reports `cannot listen` before the client's own wait ends.
pub(crate) const LISTENER_LEFT_OVER_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// How long a start pauses between two binds of an address a dead process's child still holds.
/// Why:
///  One look is a few cheap system calls,
/// and a pause keeps the tries from spinning a processor of a busy host
///  while leaving more than one try under `LISTENER_LEFT_OVER_WAIT`.
pub(crate) const LISTENER_LEFT_OVER_PAUSE: std::time::Duration =
    std::time::Duration::from_millis(60);

/// The wait between two binds,
/// run on the process's runtime so no worker blocks on a clock.
fn pause_between_listener_binds(pause: std::time::Duration) {
    let _slept = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
        tokio::time::sleep(pause).await;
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
///  one that cannot be judged,
///  whether taken or refused,
///  leaves the address alone as before.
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
                    AddressHolder::Living | AddressHolder::Untold | AddressHolder::Unknown => {
                        return Err(error);
                    }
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
