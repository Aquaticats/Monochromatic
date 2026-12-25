//! The playing track's part of the screen state:
//! records its name,
//! length and queue position,
//! follows its folder,
//! and resets the seek bar when no track follows.

/// Import the window whose playing-track fields are written.
/// What:
///     `AppWindow` is the window Slint generates.
/// Why:
///     the deck and keyboard read the same facts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from "./app_window";
/// ```
use crate::AppWindow;

/// Import the shared time formatter.
/// What:
///     `format_time` renders seconds as a track-length clock.
/// Why:
///     the duration label and the reset seek label use the same clock as playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatTime } from "./main";
/// ```
use crate::format_time;

/// Import the state writer.
/// What:
///     `write_screen` borrows the screen state to change it.
/// Why:
///     the engine's track change is stored before the window shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeScreen } from "./ui_screen";
/// ```
use crate::ui_screen::write_screen;

/// Import the Slint component-handle trait.
/// What:
///     `ComponentHandle` gives the `set_*` methods on the window.
/// Why:
///     every function here writes one playing-track property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: methods on the window object.
/// ```
use slint::ComponentHandle;

/// What:
/// `reset_position` puts the seek bar and the elapsed label back to the start.
/// Why:
/// when the playing file leaves the folder no `NowPlaying` follows,
/// and the rate-limited `Position` reset can be dropped,
/// which left `0:02` next to `0:00` (the polish review finding PB2).
pub(super) fn reset_position(app: &AppWindow) {
    {
        let mut state = write_screen();
        state.position = 0.0;
    }
    app.set_position(0.0);
    app.set_position_text(format_time(0.0).into());
}

/// What:
/// `pub(crate) fn set_now_playing(app, index, name, duration)` records the playing track in the screen state and shows its name,
/// length and queue position in the window.
/// Why:
/// The engine reports each track load once;
/// the deck and the keyboard code then read the same facts from the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setNowPlaying(app: AppWindow, index: number | null, name: string, duration: number): void {
///  state.trackName = name; state.duration = duration; state.currentIndex = index;
///  app.trackName = name; app.duration = duration; app.durationText = formatTime(duration); app.currentIndex = index ?? -1;
/// }
/// ```
pub(crate) fn set_now_playing(
    app: &AppWindow,
    index: Option<usize>,
    name: &str,
    duration: f64,
) {
    {
        let mut state = write_screen();
        state.track_name = name.to_string();
        state.duration = duration;
        state.current_index = index;
    }
    app.set_track_name(name.into());
    app.set_duration(duration as f32);
    app.set_duration_text(format_time(duration).into());
    app.set_current_index(match index {
        Some(position) => i32::try_from(position).unwrap_or(-1),
        None => -1,
    });
}

/// What:
/// `follow_playing` moves the selected folder to the folder that holds the playing track.
/// Why:
/// the list keeps the playing track visible when playback moves to another folder.
pub(super) fn follow_playing(index: Option<usize>) {
    let Some(queue_index) = index else {
        return;
    };
    {
        let mut state = write_screen();
        let page = state.page_key_of_index(queue_index);
        if let Some(page_key) = page {
            state.selected_key = page_key;
        }
    }
}
