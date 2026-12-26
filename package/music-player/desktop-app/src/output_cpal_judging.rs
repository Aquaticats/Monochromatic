//! Pure rules for judging a sound output on the cpal backend:
//! which stream reports end it,
//! what an error leaves for the engine's thread to look into,
//! whether the device that played was pulled out,
//! whether the Windows Audio service restarted or stopped,
//! and whether a Windows default-output notice is about the console output.

/// The kinds of report a stream's error callback gets.
use cpal::ErrorKind;

/// What:
///     `matches!` answers whether the value is one of the listed forms;
///     `!` negates it.
///     A glitch,
///     a refused real-time priority and a change the system followed by itself
///     (macOS moving its default-output stream) leave the stream playing;
///     every other report ends it.
/// Why:
///     Windows ends the stream when the default device changes (`StreamInvalidated`) or goes
///     (`DeviceNotAvailable`),
///     macOS pauses it when no device is left,
///     ALSA stops its thread;
///     each needs a new stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsStream = (kind: ErrorKind): boolean => !["xrun", "realtimeDenied", "deviceChanged"].includes(kind);
/// ```
pub(super) fn ends_stream(kind: ErrorKind) -> bool {
    return !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
    );
}

/// What an error that may mean a pull-out leaves for the engine's thread to look into.
/// What:
///     `u8` is a small whole number (not `u32`):
/// the three states fit,
/// and an atomic of it exists.
/// Why:
///     The error callback runs on the sound system's thread and may only note what it saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING = 0, ROUTE_ENDED = 1, DEVICE_NOT_AVAILABLE = 2;
/// ```
pub(super) const NOTHING: u8 = 0;
/// The stream or its route ended or changed.
pub(super) const ROUTE_ENDED: u8 = 1;
/// The device itself is not available.
pub(super) const DEVICE_NOT_AVAILABLE: u8 = 2;

/// What:
///     `Option<u8>` is "a note or nothing".
/// Why:
///     Dropouts and refused priorities leave the device where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteFor(kind: ErrorKind): number | undefined
/// ```
pub(super) fn note_for(kind: ErrorKind) -> Option<u8> {
    // What:     `match` picks by the variant; `|` is "or", `_` every other one.
    //           `Some(x)` is "there is one", `None` "there is none".
    // Why:      Three kinds can follow a pulled plug.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    return match kind {
        ErrorKind::DeviceNotAvailable => Some(DEVICE_NOT_AVAILABLE),
        ErrorKind::StreamInvalidated | ErrorKind::DeviceChanged => Some(ROUTE_ENDED),
        _ => None,
    };
}

/// Whether the output a stream was opened on was pulled out.
/// Where a device's name outlives it (ALSA's `default`),
/// only the error can say;
/// elsewhere the device is gone when the system no longer lists it.
/// What:
///     `Option<&str>` is a borrowed text or nothing;
/// `Option<&[String]>` is a borrowed list of owned texts,
/// or nothing when unreadable.
/// Why:
///     A pure function of what was seen,
/// so it is tested without a device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pulledOut(note: number, namesOutlive: boolean, openedOn: string | undefined, present: string[] | undefined): boolean
/// ```
pub(super) fn pulled_out(
    note: u8,
    names_outlive_devices: bool,
    opened_on: Option<&str>,
    present: Option<&[String]>,
) -> bool {
    // What:     `let ... else` returns early when there is no list; `?` would need an Option return.
    // Why:      An unreadable device list is unknown, not empty, so it pauses nothing on every system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (present === undefined) return false;
    // ```
    let Some(now_present) = present else {
        return false;
    };
    if names_outlive_devices {
        return note == DEVICE_NOT_AVAILABLE;
    }
    // What:     `is_some_and` asks only when there is a name; `.iter().any(...)` is TS's `.some(...)`.
    // Why:      An unknown name proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openedOn !== undefined && !present.includes(openedOn);
    // ```
    return opened_on.is_some_and(|old| return !now_present.iter().any(|name| return name == old));
}

/// What:
///     `enum AudioService` is the Windows Audio service's state when an output was opened or judged:
///     either running with its process id,
///     or not running.
/// Why:
///     A restarted service has another process id,
///     and a stopped one has none;
///     both mean a missing device was not pulled out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioService = { running: true; pid: number } | { running: false };
/// ```
#[cfg(any(target_os = "windows", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AudioService {
    /// The service runs under this process id.
    Running(
        /// What:
        ///     `u32` is the unsigned 32-bit whole number Windows reports as the service's
        ///     process id;
        ///     sibling `u64` is wider than the Win32 field and `i32` would allow
        ///     impossible negative ids.
        /// Why:
        ///     Comparing this id with a later reading tells a restarted service from the same
        ///     one.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // { running: true, pid: number }
        /// ```
        u32,
    ),
    /// The service is not running (stopped or starting or stopping).
    NotRunning,
}

/// Whether the Windows Audio service is another process now,
/// or not running.
/// What:
///     `Option<AudioService>` is unknown when it could not be read.
/// Why:
///     A device gone while the service restarted was not pulled out,
///     so the music goes on when the output is back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceRestarted(opened: AudioService | undefined, now: AudioService | undefined): boolean
/// ```
#[cfg(any(target_os = "windows", test))]
pub(super) fn service_restarted(
    opened: Option<AudioService>,
    now: Option<AudioService>,
) -> bool {
    return match now {
        Some(AudioService::NotRunning) => true,
        Some(AudioService::Running(pid)) => match opened {
            Some(AudioService::Running(before)) => before != pid,
            _ => false,
        },
        None => false,
    };
}

/// Whether a Windows endpoint notification is about the console output moving.
/// Why:
///     Only the render console default matters to the player's output;
///     other flows and roles leave the sound where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputChanged(isRender: boolean, isConsole: boolean): boolean { return isRender && isConsole; }
/// ```
#[cfg(any(target_os = "windows", test))]
pub(super) fn default_output_changed(
    is_render: bool,
    is_console: bool,
) -> bool {
    return is_render && is_console;
}
