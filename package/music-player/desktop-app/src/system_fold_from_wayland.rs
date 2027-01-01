//! What Wayland says about a fold in a window,
//! today:
//! no fold is known (D210).
//!
//! What was looked for:
//! a Wayland protocol that reports a fold's rectangle and whether it hides pixels.
//! What was found instead:
//! - [wayland-protocols](https://gitlab.freedesktop.org/wayland/wayland-protocols) has no fold or display-feature protocol.
//! - [`wl_output`](https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_output) reports geometry,
//!   modes,
//!   scale and transform,
//!   not a fold in the output.
//! - Wayland had nothing that reports a fold on 2026-12-31 (D210).
//!
//! When a Wayland protocol reports the fold rectangle,
//! this file's `follow` asks it now and listens for changes.

/// The answer type the window uses.
use crate::fold::FoldAnswer;

/// What:
/// `Followed` is what the listener keeps to go on hearing changes.
/// Why:
/// the window keeps it for its lifetime;
/// this Wayland stub has nothing to keep yet.
pub(super) struct Followed;

/// What:
/// `follow` asks Wayland for the fold in this window and calls `tell` with each later answer.
/// Why:
/// it is the one function per system that the window calls;
/// today it answers that no fold is known and keeps the callback place for the adapter that will ask Wayland.
pub(super) fn follow(tell: impl Fn(FoldAnswer) + Send + 'static) -> Followed {
    tracing::info!(
        platform = "wayland",
        source = "no Wayland protocol reports a fold here yet (D210)",
        "the system's fold"
    );
    tell(FoldAnswer::NoFoldKnown);
    return Followed;
}
