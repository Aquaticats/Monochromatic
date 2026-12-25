//! The words of the `playwire` library,
//! filled from the app's.

/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time.
/// Why:
///     The start of a run,
/// counted from 1970,
/// is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `number` of milliseconds.
/// ```
use std::time::Duration;

/// Imports the snapshot the media controls library is given.
/// What:
///     `PlaybackState` is `playwire`'s "everything about what is playing now".
/// Why:
///     It is the only thing `playwire` takes after the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaMetadata } from 'lib.dom';
/// ```
use playwire::PlaybackState;
/// Imports the library's record of who the app is.
/// What:
///     `PlayerConfig` is given once,
/// when `playwire` starts.
/// Why:
///     The names each system shows come from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlayerConfig } from 'playwire';
/// ```
use playwire::PlayerConfig;
/// Imports the library's record of one track.
/// What:
///     `Track` is the texts of one track inside a `PlaybackState`.
/// Why:
///     The title and the artist line go there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaMetadata } from 'lib.dom';
/// ```
use playwire::Track;

/// Imports who the app is and what it plays.
/// What:
///     The crate's own `Identity`.
/// Why:
///     The source of `PlayerConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::Identity;
/// Imports what the app plays.
/// What:
///     The crate's own `NowPlaying`.
/// Why:
///     The source of `PlaybackState`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::NowPlaying;

/// What:
///     The start of every track's id on MPRIS;
///     `&str` is borrowed text,
///     here one built into the program.
/// Why:
///     Under a path of our own,
///     two players' track ids never collide in a panel's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACK_ID_PREFIX = '/dev/monochromatic/media_controls/track';
/// ```
pub(crate) const TRACK_ID_PREFIX: &str = "/dev/monochromatic/media_controls/track";

/// What:
///     `u32` is a 32 bit whole number (a process id is one).
///     `format!` builds owned text;
///     `{}` takes each argument.
/// Why:
///     The part of the bus name after `org.mpris.MediaPlayer2.`,
///     one per run,
///     so a second copy of the app
///     takes no name from the first.
///     The start time is in it because sandboxes give the same process ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const busName = (appId: string, processId: number, started: number) => `${appId}.instance${processId}_${started}`;
/// ```
pub(crate) fn bus_name(
    app_id: &str,
    process: u32,
    started: Duration,
) -> String {
    // `as_nanos` is the whole span in billionths of a second.
    return format!("{app_id}.instance{process}_{}", started.as_nanos());
}

/// What:
///     `.clone()` copies owned text out of the borrowed record.
///     `..PlayerConfig::default()` fills the fields not named here with the library's own defaults.
/// Why:
///     Tells `playwire` who the app is.
///     No addresses can be opened,
///     so none are claimed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playerConfig(identity: Identity, busName: string): PlayerConfig
/// ```
pub(crate) fn player_config(
    identity: &Identity,
    name_on_the_bus: String,
) -> PlayerConfig {
    return PlayerConfig {
        identity: identity.app_name.clone(),
        bus_name: name_on_the_bus,
        desktop_entry: identity.desktop_entry.clone(),
        // `.to_string()` copies the built-in text into owned text.
        track_id_prefix: TRACK_ID_PREFIX.to_string(),
        // `Vec::new()` is the empty list.
        supported_uri_schemes: Vec::new(),
        supported_mime_types: Vec::new(),
        hwnd: identity.windows_window_handle,
        // `Some(..)` is the "there is a value" case of `Option`.
        app_media_id: Some(identity.windows_app_user_model_id.clone()),
        ..PlayerConfig::default()
    };
}

/// What:
///     `vec![x]` is a list of one.
/// Why:
///     The snapshot for one publication.
///     Two things `playwire` would get wrong by itself:
///     a track without a title is named "Orchard" on Windows,
///     so the app's name stands in;
///     and its volume starts at zero,
///     which a panel shows as muted,
///     so full volume is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playbackState(now: NowPlaying, appName: string): PlaybackState
/// ```
pub(crate) fn playback_state(
    now_playing: &NowPlaying,
    app_name: &str,
) -> PlaybackState {
    let title = if now_playing.title.is_empty() {
        app_name.to_string()
    } else {
        now_playing.title.clone()
    };
    let artists = if now_playing.artist_line.is_empty() {
        Vec::new()
    } else {
        vec![now_playing.artist_line.clone()]
    };
    let mut state = PlaybackState {
        track: Some(Track {
            id: now_playing.track_number.to_string(),
            title,
            artists,
            ..Track::default()
        }),
        playing: now_playing.playing,
        position: now_playing.position,
        duration: now_playing.duration,
        volume: 1.0,
        ..PlaybackState::default()
    };
    // `is_some` is "there is a value": a track of unknown length cannot be sought.
    state.capabilities.can_seek = now_playing.duration.is_some();
    return state;
}

/// What:
///     The test file beside this one,
///     compiled only for tests.
/// Why:
///     The filling is tested without a system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // what_playwire_is_told.unit.test.ts
/// ```
#[cfg(test)]
#[path = "what_playwire_is_told_tests.rs"]
mod tests;
