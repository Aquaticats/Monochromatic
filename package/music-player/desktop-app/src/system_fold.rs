//! Where the desktop system says a fold crosses the window,
//! and changes while the window stays open (D210).
//!
//! What:
//! one module for each system answers the same `FoldAnswer`,
//! now and at every later change through `follow`'s callback.
//! On every supported system the answer is "no fold known" today,
//! because the system has no public call that reports a fold's rectangle:
//! - Windows:
//!   `system_fold_from_windows.rs`
//! - macOS:
//!   `system_fold_from_macos.rs`
//! - Wayland:
//!   `system_fold_from_wayland.rs`
//! Why:
//! the window already uses the answer,
//! and each adapter file is the one place to give that system's answer when one exists.

/// The fold answer each system adapter returns for this window.
use crate::fold::FoldAnswer;

/// What:
/// `of_this_system` is the adapter for the system this binary runs on.
/// Why:
/// the window names one follow function that works on every target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ofThisSystem from "./system_fold_from_wayland";
/// ```
#[cfg(target_os = "linux")]
#[path = "system_fold_from_wayland.rs"]
mod of_this_system;

/// What:
/// `of_this_system` on macOS is the macOS adapter file.
/// Why:
/// macOS gets its own small file that says what was looked for and not found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ofThisSystem from "./system_fold_from_macos";
/// ```
#[cfg(target_os = "macos")]
#[path = "system_fold_from_macos.rs"]
mod of_this_system;

/// What:
/// `of_this_system` on Windows is the Windows adapter file.
/// Why:
/// Windows gets its own small file that says what was looked for and not found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ofThisSystem from "./system_fold_from_windows";
/// ```
#[cfg(windows)]
#[path = "system_fold_from_windows.rs"]
mod of_this_system;

/// What:
/// `of_this_system` on any other target answers that no fold is known.
/// Why:
/// the window still builds on a target with no adapter file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ofThisSystem = { follow(tell) { tell({ fold: null }); return {}; } };
/// ```
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod of_this_system {
    /// Import the fold answer the unsupported target's `follow` hands to its callback.
    use crate::fold::FoldAnswer;

    /// What:
    /// `Followed` is the empty record of a listener that keeps nothing.
    /// Why:
    /// the caller holds it for the lifetime of the answer.
    pub(super) struct Followed;

    /// What:
    /// `follow` tells `NoFoldKnown` once.
    /// Why:
    /// the window still gets one answer on an unsupported target.
    pub(super) fn follow(tell: impl Fn(FoldAnswer) + Send + 'static) -> Followed {
        tell(FoldAnswer::NoFoldKnown);
        return Followed;
    }
}

/// What:
/// `Following` is what must live as long as the system's fold answer is followed.
/// Why:
/// the caller keeps this value for the window's lifetime,
/// as `system_motion::Following` and `system_text_scale::Following` do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Following = { readonly system: Followed };
/// ```
pub struct Following {
    /// What:
    /// `_system` is what the system's module keeps to go on hearing changes.
    /// Why:
    /// dropping this value ends the following of the system's fold answer.
    _system: of_this_system::Followed,
}

/// What:
/// `follow` asks the system for its fold now and at every later change,
/// and calls `tell` with each answer.
/// Why:
/// a fold and the window's place on it change while the window is open (D210),
/// so the window hears every answer and decides what to draw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function follow(tell: (answer: FoldAnswer) => void): Following {
///   return { system: ofThisSystem.follow(tell) };
/// }
/// ```
#[must_use]
pub fn follow(tell: impl Fn(FoldAnswer) + Send + 'static) -> Following {
    return Following {
        _system: of_this_system::follow(tell),
    };
}

/// Tests of the system fold answer's shape.
#[cfg(test)]
#[path = "system_fold_tests.rs"]
mod tests;
