//! When a publication of the app reaches the system.
//! An app publishes several times a second while it plays;
//! the system is told only what it cannot work out.
//! There is no timer here or anywhere in the crate:
//! a paused app publishes nothing,
//! so nothing wakes.

/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time,
/// never negative.
/// Why:
///     Positions and the pauses between tellings are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `number` of milliseconds.
/// ```
use std::time::Duration;
/// Imports the type of a moment.
/// What:
///     `Instant` is a moment on a clock that only goes forward;
/// two of them give a `Duration`.
/// Why:
///     The rules ask how long ago the system was last told,
/// which a wall clock set back would falsify.
///     A test makes its own moments by adding to one,
/// so no test waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// Imports what the app says it plays.
/// What:
///     `crate::` starts a path at this library's own root.
/// Why:
///     The rules compare one of these with the last one told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::NowPlaying;

/// What:
///     `const` is a value fixed while the program is built.
///     `pub(crate)` offers it inside this library only.
/// Why:
///     A position this far from where playing would have brought it is a jump,
///     told at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const JUMP = 2000;
/// ```
pub(crate) const JUMP: Duration = Duration::from_secs(2);

/// Linux stores the position it is given and does not move it,
/// so it is told once a second while playing.
pub(crate) const LINUX_REFRESH: Duration = Duration::from_secs(1);

/// Windows moves the position itself;
/// Microsoft advises telling it about every five seconds:
/// <https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/system-media-transport-controls>
pub(crate) const WINDOWS_REFRESH: Duration = Duration::from_secs(5);

/// What:
///     `Option<Duration>` is "a span,
///     or nothing",
///     and `None` is the nothing.
///     `cfg!(..)` is `true` or `false` by the system the program is built for.
/// Why:
///     How often the running system is told the position while playing:
///     never on macOS,
///     which works it out from the rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshOfThisSystem(): number | undefined
/// ```
pub(crate) fn refresh_of_this_system() -> Option<Duration> {
    if cfg!(target_os = "macos") {
        // Nothing: no refreshing.
        return None;
    }
    if cfg!(windows) {
        // `Some(..)` is the "there is a value" case of `Option`.
        return Some(WINDOWS_REFRESH);
    }
    return Some(LINUX_REFRESH);
}

/// What:
///     One publication and the moment the app made it.
/// Why:
///     A position means little without the moment it was true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Publication = { at: number; nowPlaying: NowPlaying };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct Publication {
    /// When the app published it.
    pub(crate) at: Instant,
    /// What it published.
    pub(crate) now_playing: NowPlaying,
}

/// What:
///     `&Publication` borrows the record:
///     the function reads it and the caller keeps it.
/// Why:
///     Where the position is at `at` if the track went on as it was told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedPosition(told: Publication, at: number): number
/// ```
fn expected_position(
    told: &Publication,
    at: Instant,
) -> Duration {
    if !told.now_playing.playing {
        return told.now_playing.position;
    }
    // `saturating_duration_since` answers zero rather than failing when `at` is the earlier moment.
    let moved = told
        .now_playing
        .position
        .saturating_add(at.saturating_duration_since(told.at));
    // `match` takes the `Option` apart: a known length holds the position inside the track.
    return match told.now_playing.duration {
        // `.min` is the smaller of the two.
        Some(duration) => moved.min(duration),
        None => moved,
    };
}

/// What:
///     A record of how often to refresh and of what the system was told last.
/// Why:
///     The rules need both to decide about the next publication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Telling { refresh?: number; told?: Publication }
/// ```
pub(crate) struct Telling {
    /// How often the position is told while playing;
    /// nothing for never.
    refresh: Option<Duration>,
    /// What the system took last;
    /// nothing before the first telling.
    told: Option<Publication>,
}

/// What:
///     `impl` holds the methods of a type.
/// Why:
///     The rules live with what they remember.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of the class.
/// ```
impl Telling {
    /// A system that was told nothing yet.
    pub(crate) fn new(refresh: Option<Duration>) -> Telling {
        return Telling {
            refresh,
            told: None,
        };
    }

    /// What:
    ///     `Vec<NowPlaying>` is a growable list (a sibling is the fixed array `[NowPlaying; 2]`);
    ///     `vec![..]` writes one out,
    ///     `Vec::new()` is the empty one.
    ///     `.clone()` makes an owned copy of what is only borrowed here.
    /// Why:
    ///     What to tell the system now,
    ///     in order:
    ///     nothing,
    ///     the publication,
    ///     or two for a jump while playing.
    ///     A list,
    ///     because a jump takes two tellings and a fixed array could not be empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whatToTell(latest: Publication): NowPlaying[]
    /// ```
    pub(crate) fn what_to_tell(
        &self,
        latest: &Publication,
    ) -> Vec<NowPlaying> {
        let new = &latest.now_playing;
        // `let Some(..) = .. else` takes the value out of the `Option`, or runs the block when there is none.
        // `&self.told` borrows it, so it stays in the record.
        let Some(told) = &self.told else {
            return vec![new.clone()];
        };
        let old = &told.now_playing;
        if new.track_number != old.track_number
            || new.title != old.title
            || new.artist_line != old.artist_line
            || new.duration != old.duration
            || new.playing != old.playing
        {
            return vec![new.clone()];
        }
        if !new.playing {
            // A paused app publishes only when something moved, and no later telling would correct the system.
            if new.position != old.position {
                return vec![new.clone()];
            }
            return Vec::new();
        }
        let expected = expected_position(told, latest.at);
        // `abs_diff` is the distance between the two, whichever is larger.
        if new.position.abs_diff(expected) >= JUMP {
            // `playwire` tells Linux of a jump only when the position differs by more than a second and a half
            // from the one it was given last, which a jump back soon after a telling does not.
            // So it is first given where the track would have been, and then where it is.
            // `..new.clone()` fills the other fields from a copy of `new`.
            let before_the_jump = NowPlaying {
                position: expected,
                ..new.clone()
            };
            return vec![before_the_jump, new.clone()];
        }
        // `if let Some(..)` runs only when there is a value; `&&` joins a second condition to it.
        if let Some(refresh) = self.refresh
            && latest.at.saturating_duration_since(told.at) >= refresh
        {
            return vec![new.clone()];
        }
        return Vec::new();
    }

    /// What:
    ///     `&mut self` is a borrow that may change the record.
    ///     `latest: Publication` takes ownership of the argument.
    /// Why:
    ///     Records what the system took.
    ///     A telling that failed is not recorded,
    ///     so the next one tries again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remember(latest: Publication): void
    /// ```
    pub(crate) fn remember(
        &mut self,
        latest: Publication,
    ) {
        self.told = Some(latest);
    }
}

/// What:
///     `#[cfg(test)]` compiles the next item only into the test program;
///     `#[path]` names its file.
/// Why:
///     The tests of this file stand beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // when_the_system_is_told.unit.test.ts
/// ```
#[cfg(test)]
#[path = "when_the_system_is_told_tests.rs"]
mod tests;
