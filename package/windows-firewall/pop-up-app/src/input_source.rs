//! What:
//!     Answers where the click that is being handled came from,
//!     as Windows' `GetCurrentInputMessageSource` reports it.
//! Why:
//!     Only a click Windows calls HARDWARE may count as a person's answer;
//!     a synthetic click is marked as needing Windows' permission window instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ClickSource = 'hardware' | 'other';
//! function currentClickSource(): ClickSource;
//! ```

/// What:
///     `enum ClickSource` is the small classification the state machine acts on.
/// Why:
///     Pure Linux tests can pass either value without any Windows API,
///     while the Windows layer supplies the real one from `GetCurrentInputMessageSource`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClickSource = 'hardware' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickSource {
    /// What:
    ///     `ClickSource::Hardware` means Windows reported origin `HARDWARE` for the mouse message being handled.
    /// Why:
    ///     A physical mouse,
    ///     touchpad or the virtual machine's hardware tablet produces this origin,
    ///     so it is the one source that counts as a person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'hardware'
    /// ```
    Hardware,
    /// Any other source:
    /// injected input,
    /// window messages with no source,
    /// or no input source information at all.
    Other,
}

/// Import the Windows function that reports the current input message's source.
/// What:
///     `GetCurrentInputMessageSource` is the User32 call that fills a
///     `INPUT_MESSAGE_SOURCE` for the message the window procedure is handling.
/// Why:
///     Windows itself labels a click's origin,
/// which the measurement in design G showed separates real clicks from injected ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetCurrentInputMessageSource } from 'windows-sys/Win32/UI/Input';
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::GetCurrentInputMessageSource;

/// Import the origin constant Windows uses for a hardware message.
/// What:
///     `IMO_HARDWARE` is the value `INPUT_MESSAGE_SOURCE.originId` holds when
///     Windows attributes the message to a hardware device.
/// Why:
///     Comparing against the named constant avoids a bare number in the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMO_HARDWARE = 1;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMO_HARDWARE;

/// Import the structure the call fills with device type and origin.
/// What:
///     `INPUT_MESSAGE_SOURCE` has two `i32` fields:
/// the device kind and the origin label Windows assigned.
/// Why:
///     The call needs a mutable place to write its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMessageSource = { deviceType: number; originId: number };
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::INPUT_MESSAGE_SOURCE;

/// What:
///     `fn current_click_source() -> ClickSource` asks Windows where the input
///     message currently being handled came from.
/// Why:
///     Every Allow,
///     Block and choice callback calls this first,
///     so a synthetic or window-message click cannot pass as a person's click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentClickSource(): ClickSource
/// ```
#[cfg(windows)]
pub fn current_click_source() -> ClickSource {
    // What: Prepare zeroed storage for the call's answer.
    // Why: A failed call must not read uninitialised values, so zero means "other".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let source = { deviceType: 0, originId: 0 };
    // ```
    let mut source = INPUT_MESSAGE_SOURCE {
        deviceType: 0,
        originId: 0,
    };
    // What: Ask Windows to fill the source for the message being handled now.
    // Why: The answer reflects the input currently being dispatched, which is why
    //      the call must happen at the start of the click callback.
    // Gotcha: This is an unsafe foreign call; the pointer must stay valid for
    //         the duration of the call, which the local value guarantees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { GetCurrentInputMessageSource(&mut source) };
    // ```
    let ok = unsafe { GetCurrentInputMessageSource(&mut source) };
    // What: Treat a successful call with origin HARDWARE as a hardware click.
    // Why: The design G measurement showed this origin for the virtual mouse and
    //      never for injected input or window messages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok !== 0 && source.originId === IMO_HARDWARE) return 'hardware';
    // ```
    if ok != 0 && source.originId == IMO_HARDWARE {
        // What: Return the hardware classification.
        // Why: The state machine then records the answer as a person's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'hardware';
        // ```
        return ClickSource::Hardware;
    }
    // What: Return the other classification for every other outcome.
    // Why: Injected clicks, window messages and failed calls must all ask Windows
    //      for permission instead of counting as a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'other';
    // ```
    return ClickSource::Other;
}

/// What:
///     `fn current_click_source() -> ClickSource` is the non-Windows stub used only by Linux builds and tests.
/// Why:
///     The pure logic compiles on Linux;
///     no Linux window exists to produce a hardware click,
///     so every call answers `Other`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentClickSource(): ClickSource { return 'other'; }
/// ```
#[cfg(not(windows))]
pub fn current_click_source() -> ClickSource {
    // What: Return the never-a-person classification on Linux.
    // Why: Tests exercise the state machine by passing ClickSource values directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'other';
    // ```
    return ClickSource::Other;
}
