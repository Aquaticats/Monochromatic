//! The system's text size as one factor,
//! for the `Sp` table that scales the window's text.
//!
//! On Linux the factor is read through the desktop's settings portal
//! (`src/system_text_scale_from_the_linux_portal.rs`)
//! and handed to the listener now and at every change.
//! Every answer,
//! or no answer at all,
//! stays inside the range Android's font scale accepts,
//! and no answer means 100%.
//! Windows and macOS stay at 100% for now.

/// What:
///     Linux loads the portal reader from `src/system_text_scale_from_the_linux_portal.rs`.
/// Why:
///     The portal module needs zbus,
///     which only the Linux dependency table provides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ofThisSystem from "./system_text_scale_from_the_linux_portal";
/// ```
#[cfg(target_os = "linux")]
#[path = "system_text_scale_from_the_linux_portal.rs"]
mod of_this_system;

/// What:
///     On every other system this module stays at 100%,
///     so the window's table has one function to follow everywhere.
/// Why:
///     Windows and macOS have no reading of their system text size yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ofThisSystem = {
///   follow(tell: (factor: number) => void) { tell(1.0); return { followed: true }; },
/// };
/// ```
#[cfg(not(target_os = "linux"))]
mod of_this_system {
    /// What:
    ///     Nothing is kept:
    ///     the factor stays at 100% for now.
    /// Why:
    ///     `follow` already handed the one answer on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Followed = {};
    /// ```
    pub(super) struct Followed;

    /// What:
    ///     Calls `tell` once with 100% and logs that no system setting was read.
    /// Why:
    ///     The window's table still gets one factor on systems without a reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function follow(tell: (factor: number) => void): Followed {
    ///   log.info({ factor: 1.0, source: "no system text size setting is read on this system yet" }, "the system's text scale");
    ///   tell(1.0);
    ///   return {};
    /// }
    /// ```
    pub(super) fn follow(tell: impl Fn(f32) + Send + 'static) -> Followed {
        let factor: f32 = 1.0;
        // The one status line names the factor and where it came from (AGENTS.md `LOG`).
        tracing::info!(
            factor,
            source = "no system text size setting is read on this system yet",
            "the system's text scale"
        );
        tell(factor);
        // What:     `Followed` is the empty record of a listener that keeps nothing.
        // Why:      The caller holds it for the lifetime of the setting it follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {};
        // ```
        return Followed;
    }
}

/// What:
///     What must live as long as the text scale is followed.
/// Why:
///     The caller keeps the returned value for the window's lifetime,
///     as `system_motion::Following` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Following = { readonly system: Followed };
/// ```
pub struct Following {
    /// What:
    ///     What the system's module keeps to go on hearing changes.
    /// Why:
    ///     Dropping this value is how the caller stops following the setting.
    _system: of_this_system::Followed,
}

/// What:
///     Follows the system's text size factor,
///     now and at every change,
///     and calls `tell` with each new factor.
/// Why:
///     The `Sp` table is built from this one number,
///     and the listener must hear when the system changes it while the player runs.
///     Call it on any thread;
///     `tell` runs on the following thread and must hand its answer to the window itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function follow(tell: (factor: number) => void): Following {
///   return { system: ofThisSystem.follow(tell) };
/// }
/// ```
#[must_use]
pub fn follow(tell: impl Fn(f32) + Send + 'static) -> Following {
    // What:     `Following { _system: ... }` keeps the system module's listener alive.
    // Why:      Dropping the returned value ends the caller's following of the setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { system: ofThisSystem.follow(tell) };
    // ```
    return Following {
        _system: of_this_system::follow(tell),
    };
}
