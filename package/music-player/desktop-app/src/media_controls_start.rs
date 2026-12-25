//! Controls that wait for the window:
//! Windows gives its media controls to a window's handle,
//! which the window gets only once the event loop runs.
//! The real controls are made at the first publication that finds a handle,
//! and nothing waits for one (D160).
//! Compiled on Windows,
//! and on every system for the tests.

/// Import the box that lets its content change through a read-only handle.
/// What:
///     `RefCell` is a box from the standard library that lends its content and checks at run time
///     that nobody else holds it while it is changed.
///     Its sibling `Cell` never lends,
/// only moves content in and out.
/// Why:
///     A publication is made through a read-only handle,
///     and the controls made at the first one are used in place afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be changed, so there is nothing to import.
/// ```
use std::cell::RefCell;

/// Import what one publication says.
/// What:
///     `NowPlaying` holds the track's number,
/// texts,
/// length,
/// position and whether it plays.
/// Why:
///     This file only hands it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from '@monochromatic-dev/media-controls-core';
/// ```
use monochromatic_media_controls::NowPlaying;

/// Import the interface of what a publication is handed to (`src/media_controls_feed.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Publisher } from './media_controls_feed';
/// ```
use crate::media_controls_feed::Publisher;

/// What:
///     A record of two functions and what one of them made.
///     `Box<dyn Fn() -> Option<u64>>` is an owned function that answers a handle or nothing;
///     `Box<dyn Fn(u64) -> Box<dyn Publisher>>` is an owned function that makes controls for a handle;
///     `Option<Box<dyn Publisher>>` is "the controls,
///     once made".
/// Why:
///     The app passes the window's handle and the real controls;
///     a test passes its own of both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = { windowHandle: () => number | undefined; make: (handle: number) => Publisher; made?: Publisher };
/// ```
pub(crate) struct ControlsFromTheFirstWindowHandle {
    /// The window's handle,
    /// once it has one.
    window_handle: Box<dyn Fn() -> Option<u64>>,
    /// Makes the controls for that handle.
    make: Box<dyn Fn(u64) -> Box<dyn Publisher>>,
    /// The controls,
    /// once made.
    made: RefCell<Option<Box<dyn Publisher>>>,
}

/// The one way to make the record.
impl ControlsFromTheFirstWindowHandle {
    /// What:
    ///     Keep the two functions;
    ///     no controls yet.
    ///     `Self` is the record's own type,
    ///     and `None` is "nothing yet".
    /// Why:
    ///     Nothing is made before there is something to show.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(windowHandle, make) { this.windowHandle = windowHandle; this.make = make; }
    /// ```
    pub(crate) fn new(
        window_handle: Box<dyn Fn() -> Option<u64>>,
        make: Box<dyn Fn(u64) -> Box<dyn Publisher>>,
    ) -> Self {
        return Self {
            window_handle,
            make,
            made: RefCell::new(None),
        };
    }
}

/// The waiting controls are a publisher.
impl Publisher for ControlsFromTheFirstWindowHandle {
    /// What:
    ///     Hand the publication to the controls,
    ///     making them first when this is the first chance to.
    ///     `false` means nobody took it.
    /// Why:
    ///     The feed offers a publication that was not taken again,
    ///     so a restored,
    ///     paused track is not lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// publish(nowPlaying: NowPlaying | undefined): boolean
    /// ```
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool {
        // What:     `borrow_mut()` lends the content, changeable, until this function ends.
        // Why:      The first publication with a handle stores the controls here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.made) return this.made.publish(nowPlaying);
        // ```
        let mut made = self.made.borrow_mut();
        // `if let Some(controls) = ...` runs when they are made; `as_ref()` looks at them without moving them out.
        if let Some(controls) = made.as_ref() {
            return controls.publish(now_playing);
        }
        // Nothing to show is already what the system has: no controls are made for it.
        if now_playing.is_none() {
            return true;
        }
        // What:     `let Some(handle) = ... else { return false; };` names the handle when there is one, else leaves.
        //           `(self.window_handle)()` calls the function kept in that field.
        // Why:      Without a handle Windows has no controls to give.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = this.windowHandle(); if (handle === undefined) return false;
        // ```
        let Some(handle) = (self.window_handle)() else {
            return false;
        };
        // `insert` stores the new controls and lends them back.
        return made.insert((self.make)(handle)).publish(now_playing);
    }
}

/// Tests of the wait (`src/media_controls_start_tests.rs`).
#[cfg(test)]
#[path = "media_controls_start_tests.rs"]
mod tests;
