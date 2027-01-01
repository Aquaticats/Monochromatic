//! What:
//!  Times installing a page and starting Shuffle all over a growing library,
//!  at one size and at four times that size,
//!  and fails when the time grows much faster than the tracks.
//! Why:
//!  a library holds a million tracks,
//!  and starting a shuffle must not copy the list per mode or grow faster than the page;
//!  a pass that repeated work for each track would pass every correctness test
//!  and only slow down on the largest library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input;
///     `package/time-growth-with-input-size/core-rust/README.md` records its measured spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// Import the queue,
/// page and scope types the timed work builds.
/// What:
/// `PlayQueue`,
/// `Pages`,
/// `Page`,
/// `Scope` and `PlaybackMode` make one page and start Shuffle all.
/// Why:
/// starting a shuffle over a large library is the work a listener waits for when toggling the mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages, PlayQueue, PlaybackMode, Scope } from 'play-queue';
/// ```
use play_queue::{
    Page,
    Pages,
    PlayQueue,
    PlaybackMode,
    Scope,
};
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed,
/// so the timed work is not removed as unused.
/// Why:
///     A queue nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     The first track count the measurement starts from.
/// Why:
///     The shared measurement doubles a size that runs faster than 250 microseconds,
///     and a small release build can make this scope quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_TRACKS = 1_000;
/// ```
const FIRST_TRACKS: usize = 1_000;

/// What:
///     `#[test]` marks a test that times installing a page and starting Shuffle all over one growing library.
/// Why:
///     a shuffle start that copied the track list for its mode would grow with memory and time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('starts a shuffle in time that grows with the tracks', () => { ... });
/// ```
#[test]
fn time_growth_of_starting_a_shuffle_is_linear() {
    assert_time_grows_linearly(
        "installing one page and starting Shuffle all over a growing library",
        FIRST_TRACKS,
        |tracks: usize| return tracks,
        |tracks: &mut usize| {
            // What:
            // `Scope::within(0..tracks, tracks)` builds one page's positions in one pass.
            // Why:
            // installing a list prepares this page before the shuffle starts.
            let scope: Scope = Scope::within(0..*tracks, *tracks);
            // What:
            // `PlayQueue::with_rng_seed(1)` builds a deterministic queue for the timed start.
            // Why:
            // the random seed is fixed outside the shuffle's timing.
            let mut queue: PlayQueue = PlayQueue::with_rng_seed(1);
            // What:
            // `Pages::new` wraps the page, and `install` puts it in the queue.
            // Why:
            // this is the install a rescan does before a listener changes mode.
            queue.install(Pages::new(
                *tracks,
                vec![Page {
                    identity: "folder:All".to_string(),
                    scope,
                }],
            ));
            // What:
            // `set_playback_mode(ShuffleAll)` starts shuffling over the whole library.
            // Why:
            // this is the listener-visible start of Shuffle all.
            queue.set_playback_mode(PlaybackMode::ShuffleAll);
            // What:
            // `play_index(0)` chooses the first anchor and `peek_next(true)` draws the first pick.
            // Why:
            // the first draw confirms the shuffle is live over the installed page.
            queue.play_index(0);
            black_box(queue.peek_next(true));
        },
    );
}
