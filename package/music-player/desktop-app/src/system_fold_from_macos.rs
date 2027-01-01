//! What macOS says about a fold in a window,
//! today:
//! no fold is known (D210).
//!
//! What was looked for:
//! a public AppKit or display API that reports a fold's rectangle and whether it hides pixels.
//! What was found instead:
//! - [`NSScreen`](https://developer.apple.com/documentation/appkit/nsscreen) reports frames,
//!   scale factors and visible areas,
//!   not a fold in the display.
//! - No macOS display API publishes a fold rectangle or occlusion today (D210).
//!
//! When macOS publishes a call that reports the fold rectangle,
//! this file's `follow` asks it now and listens for changes.

/// The answer type the window uses.
use crate::fold::FoldAnswer;

/// What:
/// `Followed` is what the listener keeps to go on hearing changes.
/// Why:
/// the window keeps it for its lifetime;
/// this macOS stub has nothing to keep yet.
pub(super) struct Followed;

/// What:
/// `follow` asks macOS for the fold in this window and calls `tell` with each later answer.
/// Why:
/// it is the one function per system that the window calls;
/// today it answers that no fold is known and keeps the callback place for the adapter that will ask macOS.
pub(super) fn follow(tell: impl Fn(FoldAnswer) + Send + 'static) -> Followed {
    tracing::info!(
        platform = "macos",
        source = "no macOS call reports a fold here yet (D210)",
        "the system's fold"
    );
    tell(FoldAnswer::NoFoldKnown);
    return Followed;
}
