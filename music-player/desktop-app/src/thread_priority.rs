//! Scheduling priority for the decode thread.
//!  On Linux,
//! the engine thread asks rtkit (the system daemon PipeWire already uses) to raise its nice level.
//! On other platforms the function does nothing.
//! Why:
//!  Under CPU load a normal-priority decode thread can get too little time,
//!  and the ring buffer runs dry.
//! A modest nice raise keeps decoding ahead of the load.
//!  Real-time scheduling is not requested:
//! it would let a runaway decode starve the desktop.
//!
//! Mental model for a TypeScript reader:
//!  there is no TS equivalent.
//! This is a request to the OS scheduler,
//!  made over D-Bus,
//! that changes how often the kernel picks this thread to run.

/// What:
///      `pub const DECODE_NICE_LEVEL: i32 = -10;`.
///  The nice level requested for the decode thread.
/// Why:
///       rtkit allows down to -15 on this host (`MinNiceLevel`);
/// -10 gives the decoder about nine times the share of a normal thread without taking everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECODE_NICE_LEVEL = -10;
/// ```
pub const DECODE_NICE_LEVEL: i32 = -10;

/// What:
///      `pub fn nice_level_is_allowed(nice: i32) -> bool`.
///  Whether a nice level is inside the range rtkit accepts (-15 to 0 on Linux).
/// Why:
///       Keeps the requested constant honest;
/// a request outside the range would only fail at runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function niceLevelIsAllowed(nice: number): boolean { return nice >= -15 && nice <= 0; }
/// ```
pub fn nice_level_is_allowed(nice: i32) -> bool {
    return (-15..=0).contains(&nice);
}

#[cfg(target_os = "linux")]
/// What:
///     `pub struct PriorityService` names where the request for a nice level goes:
///     which bus,
///     and the service,
///     object and interface on it.
///     The fields are `&'static str`,
///     text built into the program (the sibling `String` owns a copy made while running).
/// Why:
///     A Flatpak cannot reach the system bus,
///     where rtkit listens;
///     the desktop portal passes the request on,
///     and translates the sandbox's thread numbers to the computer's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PriorityService = { sessionBus: boolean; destination: string; path: string; interface: string };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct PriorityService {
    /// Whether the request goes over the session bus rather than the system bus.
    pub session_bus: bool,
    /// Bus name of the service.
    pub destination: &'static str,
    /// Object the method is called on.
    pub path: &'static str,
    /// Interface that holds the method.
    pub interface: &'static str,
}

#[cfg(target_os = "linux")]
/// What:
///     `pub fn priority_service(in_flatpak: bool) -> PriorityService` picks the portal inside a Flatpak
///     and rtkit itself everywhere else.
/// Why:
///     Outside a Flatpak nothing changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const priorityService = (inFlatpak: boolean): PriorityService => inFlatpak ? portal : rtkit;
/// ```
pub fn priority_service(in_flatpak: bool) -> PriorityService {
    // What:     `if` returns one of two records; `return` leaves early with the first.
    // Why:      Each record is what one of the two ways needs.
    if in_flatpak {
        return PriorityService {
            session_bus: true,
            destination: "org.freedesktop.portal.Desktop",
            path: "/org/freedesktop/portal/desktop",
            interface: "org.freedesktop.portal.Realtime",
        };
    }
    return PriorityService {
        session_bus: false,
        destination: "org.freedesktop.RealtimeKit1",
        path: "/org/freedesktop/RealtimeKit1",
        interface: "org.freedesktop.RealtimeKit1",
    };
}

#[cfg(target_os = "linux")]
/// What:
///      `pub fn raise_current_thread_for_decode() -> bool`.
///  Asks rtkit to set the calling thread's nice level to `DECODE_NICE_LEVEL`.
///  Returns whether rtkit accepted the request.
/// Why:
///       rtkit is the only unprivileged way to lower a nice value,
/// since this user has no RLIMIT_NICE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raiseCurrentThreadForDecode(): boolean { ... }
/// ```
pub fn raise_current_thread_for_decode() -> bool {
    // What:     `let connection = match Connection::system() { ... };`. Open the system bus,
    //           where rtkit lives. A failure is logged and playback continues at normal priority.
    // Why:      Priority is an optimisation; missing it must never stop playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const connection = await systemBus(); // on failure: log, return false
    // ```
    let service: PriorityService = priority_service(crate::identity::flatpak_id().is_some());
    // What:     `if ... { a } else { b }` as a value picks the builder of the bus the service is on.
    // Why:      The portal listens on the session bus, rtkit on the system bus.
    let builder = if service.session_bus {
        zbus::connection::Builder::session()
    } else {
        zbus::connection::Builder::system()
    };
    let connection = match crate::dbus_step_bound::connect(
        builder,
        crate::dbus_step_bound::DBUS_STEP_BOUND,
    ) {
        Ok(connection) => connection,
        Err(error) => {
            tracing::warn!(error = %error, session_bus = service.session_bus, "bus unavailable; decode thread keeps normal priority");
            return false;
        }
    };
    let process = u64::from(std::process::id());
    // SAFETY: `gettid` takes no arguments and cannot fail.
    let thread = u64::from(unsafe { libc::gettid() } as u32);
    // What:     `connection.call_method(...MakeThreadHighPriorityWithPID...)`. Ask rtkit to
    //           set this thread's nice level. The WithPID variant is the one rtkit accepts
    //           for threads named by their kernel thread id.
    // Why:      The request is the same one PipeWire makes for its own threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rtkit.MakeThreadHighPriorityWithPID(pid, tid, DECODE_NICE_LEVEL);
    // ```
    let result = crate::dbus_step_bound::step(connection.call_method(
        Some(service.destination),
        service.path,
        Some(service.interface),
        "MakeThreadHighPriorityWithPID",
        &(process, thread, DECODE_NICE_LEVEL),
    ));
    if let Err(error) = result {
        tracing::warn!(error = %error, "rtkit refused the decode thread priority; keeping normal priority");
        return false;
    }
    tracing::info!(
        nice = DECODE_NICE_LEVEL,
        service = service.interface,
        "decode thread raised by rtkit"
    );
    return true;
}

#[cfg(not(target_os = "linux"))]
/// What:
///      `pub fn raise_current_thread_for_decode() -> bool`.
///  No-op on this platform:
/// always returns `false`.
/// Why:
///       Only Linux has rtkit;
/// macOS and Windows keep their own scheduling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raiseCurrentThreadForDecode(): boolean { return false; }
/// ```
pub fn raise_current_thread_for_decode() -> bool {
    return false;
}

/// Unit tests of `thread_priority`,
/// in the sidecar file `thread_priority_tests.rs`.
/// Role of the module:
/// scheduling priority for the decode thread.
#[cfg(test)]
#[path = "thread_priority_tests.rs"]
mod tests;
