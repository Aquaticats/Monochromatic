//! Applying the engine's messages to the state and the window.
//!
//! What:
//! `apply_update` is the one place an engine message changes the screen state,
//! `set_now_playing` records the playing track,
//! `follow_playing` moves the folder selection after it,
//! and `reset_position` clears the seek bar for a new track.
//! Why:
//! every queue,
//! playing and position change arrives here,
//! so the rules that follow one message are read together,
//! split from `src/ui_screen.rs` to stay within the line budget.

/// What:
///      `use music_player::command::Update` brings the message an engine update arrives
///           as.
/// Why:
///      The function matches on it,
///  and the enum is the library's only description of an update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from "music_player/command";
/// ```
use music_player::command::Update;
/// What:
///      `use music_player::track_measure::apply_measures` brings the function that
///           writes reported measures into the state.
/// Why:
///      A measure message is applied by the library,
///  so this binding only forwards it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_measures } from "music_player/track_measure";
/// ```
use music_player::track_measure::apply_measures;

/// What:
///      `use crate::ui_playback::playback_mode_to_int` brings the conversion of a
///           playback mode to the window's integer.
/// Why:
///      The window stores the mode as an integer,
///  and the library type is what an update carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { playback_mode_to_int } from "./ui_playback";
/// ```
use crate::ui_playback::playback_mode_to_int;

/// What:
///      `use crate::{...}` brings the window and the time formatter the update writes through.
/// Why:
///      Every arm of the match ends in a window property,
///  and the duration text is formatted by one shared function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow, format_time } from "./main";
/// ```
use crate::{
    AppWindow,
    format_time,
};

/// Imports the thread that frees what a new list replaces.
use music_player::prepared_track_list::free_elsewhere;

/// What:
///      `use super::{project, write_screen}` brings the projection and the state writer.
/// Why:
///      An update writes the state first and then projects it,
///  and both live in the parent module and its projection child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { project, write_screen } from "./ui_screen";
/// ```
use super::{
    project,
    write_screen,
};

/// The messages that give the window its list,
/// applied by a file of their own.
#[path = "ui_screen_update_lists.rs"]
mod lists;
/// Import the functions that list them.
/// What:
///     Each puts one message's list on the window.
/// Why:
///     `apply_update` hands those messages to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listTheRowsOfAWalk, listTheWholeQueue } from "./ui_screen_update_lists";
/// ```
use lists::{
    list_the_rows_of_a_walk,
    list_the_whole_queue,
};

/// The playing track's part of the state,
/// applied by a file of their own.
#[path = "ui_screen_update_now_playing.rs"]
mod now_playing;
/// Import the functions that update the playing track.
/// What:
///     Each records the playing row,
///     its folder or the reset seek bar.
/// Why:
///     `apply_update` hands those messages to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { followPlaying, resetPosition, setNowPlaying } from "./ui_screen_update_now_playing";
/// ```
use now_playing::{
    follow_playing,
    reset_position,
    set_now_playing,
};

/// What:
/// `apply_update` applies one engine message to the state and the window.
/// Why:
/// queue changes reset the folder selection,
/// playing-track changes follow the playing folder,
/// and position and playing changes only touch their own window properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyUpdate(app: AppWindow, update: Update): void { ... }
/// ```
pub(crate) fn apply_update(
    app: &AppWindow,
    update: &Update,
) {
    match update {
        Update::Library(paths) => {
            let mut state = write_screen();
            // The engine's own list, shared: a copy of a million paths is a pause a person sees, and so is
            // freeing the list it replaces, which another thread does.
            // The names of this list come in the next message, and `set_names` installs both together.
            free_elsewhere(state.paths_to_come.replace(std::sync::Arc::clone(paths)));
        }
        // The rows a running walk has found, or the queue's own list put back when the walk is given up.
        Update::WalkedList {
            paths,
            names,
            current,
            walking,
        } => list_the_rows_of_a_walk(app, paths, names, *current, *walking),
        Update::Queue(names) => list_the_whole_queue(app, names),
        Update::NowPlaying {
            index,
            name,
            duration,
        } => {
            // The position goes back first: `project` publishes the deck to the media controls, and a new track must
            // not be published with the old one's position.
            reset_position(app);
            set_now_playing(app, *index, name, *duration);
            follow_playing(*index);
            project(app);
            crate::ui_state_log::emit(app, "now-playing");
        }
        Update::Reconciled {
            names,
            index,
            name,
            duration,
        } => {
            tracing::info!(
                rows = names.len(),
                "the library list was reconciled in the window"
            );
            let (library, had_a_row) = {
                let mut state = write_screen();
                // Whether a row was marked before: a visit's song loaded early had none until now.
                let had_a_row: bool = state.current_index.is_some();
                let library = state.set_names_keeping_place(names.clone());
                state.walked = false;
                state.loaded = true;
                state.reading = false;
                (library, had_a_row)
            };
            crate::ui_search::feed_library_names(library);
            set_now_playing(app, *index, name, *duration);
            // A song that first gets its row now brings its page to the front, as after a walk.
            if !had_a_row && index.is_some() {
                follow_playing(*index);
            }
            if index.is_none() {
                reset_position(app);
            }
            project(app);
        }
        Update::Position(secs) => {
            {
                let mut state = write_screen();
                state.position = *secs;
            }
            app.set_position(*secs as f32);
            app.set_position_text(format_time(*secs).into());
            crate::ui_state_log::emit(app, "position");
        }
        Update::Playing(on) => {
            {
                let mut state = write_screen();
                state.playing = *on;
            }
            app.set_playing(*on);
            crate::ui_state_log::emit(app, "playing");
        }
        Update::PlaybackLevel {
            path,
            gain,
        } => {
            // Only the open dialog for this file takes its own level.
            crate::ui_file_details::apply_playback_level_update(app, path, *gain);
        }
        Update::Measures(measures) | Update::CachedMeasures(measures) => {
            let (shown_changed, details_changed) = {
                let mut state = write_screen();
                let before = state.details_measure();
                apply_measures(&mut state.measures, measures);
                let after = state.details_measure();
                let mut shown_changed = state.measures_touch_selected_page(measures);
                // An installed decoder can disappear while its old measurements remain available.
                if let Update::Measures(current) = update {
                    for (path, measure) in current {
                        if measure.peak_dbtp.is_some() && state.unplayable.remove(path) {
                            tracing::info!(path = %path.display(), "a marked file now decodes");
                            shown_changed = true;
                        }
                    }
                }
                (shown_changed, before != after)
            };
            // The inspected path can still be visible in the dialog after a change of page.
            if details_changed {
                crate::ui_file_details::refresh_details(app);
            }
            if shown_changed {
                crate::ui_screen_throttle::project_soon(app);
            }
        }
        // The window draws no analysis indicator (D107); the system indicator takes this update in main.rs.
        Update::Analysis {
            done,
            total,
        } => crate::ui_notification_reason::measuring(app, *done, *total),
        Update::SourceRoot(name) => {
            crate::ui_file_details::cancel_pending();
            {
                let mut state = write_screen();
                state.set_source_root_name(name.clone());
            }
            project(app);
        }
        Update::OpenedSongs(opened) => {
            write_screen().set_opened_songs(*opened);
        }
        Update::OpenedFolderWritable {
            folder,
            writable,
        } => {
            write_screen()
                .opened_folder_writable
                .insert(folder.clone(), *writable);
        }
        // The Search index takes scan batches on the engine thread (main.rs); the window has nothing to draw for them.
        Update::ScanBatch {
            ..
        } => {}
        // What:     The arm takes the folder's name and whether its drive answered.
        // Why:      The empty window says which folder it waits for.
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'folderAway': state.sourceRootName = name; state.folderAway = answering;
        // ```
        Update::FolderAway {
            name,
            answering,
        } => {
            {
                let mut state = write_screen();
                state.reading = false;
                state.set_source_root_name(Some(name.clone()));
                // `Some(...)` is the present value of an `Option`.
                state.folder_away = Some(*answering);
            }
            project(app);
        }
        // A folder that goes away while the player runs has a file of its own.
        Update::FolderGone {
            ..
        }
        | Update::FolderBack
        | Update::TapFolderGone {
            ..
        } => crate::ui_folder_gone::apply(app, update),
        // A folder that is denied, or two that fit the saved one equally, is named with words of its own.
        Update::FolderDenied {
            name,
        }
        | Update::FolderTwoFit {
            name,
        } => {
            {
                let mut state = write_screen();
                state.reading = false;
                state.set_source_root_name(Some(name.clone()));
                // `matches!` says which of the two arrived.
                state.folder_two_fit = matches!(update, Update::FolderTwoFit { .. });
                state.folder_denied = !state.folder_two_fit;
            }
            project(app);
        }
        Update::Reading {
            name,
        } => {
            crate::ui_file_details::cancel_pending();
            tracing::info!(name = %name, "the folder is being read");
            {
                let mut state = write_screen();
                state.walked = false;
                state.reading = true;
                state.set_source_root_name(Some(name.clone()));
            }
            project(app);
        }
        // The window marks the rows only (D122): the words about these files go to the desktop as a system notification,
        // which main.rs hands to the unplayable notifier on the engine thread, so no message is drawn here.
        Update::Unplayable(paths) => {
            tracing::warn!(
                files = paths.len(),
                "files that cannot be played are marked on their rows"
            );
            {
                let mut state = write_screen();
                state.unplayable.extend(paths.iter().cloned());
            }
            project(app);
        }
        Update::NoSound(paths) => {
            tracing::info!(
                files = paths.len(),
                "files that have no sound are marked on their rows"
            );
            {
                let mut state = write_screen();
                state.unplayable.extend(paths.iter().cloned());
            }
            project(app);
        }
        // The lasting state goes to the desktop as a system notification (D148); the line under the track title and the
        // controls' description say it for as long as it lasts (D150).
        Update::AudioUnavailable {
            reason,
        } => {
            tracing::warn!(%reason, "no audio output is available");
            crate::ui_system_notices::no_sound_output(app);
        }
        Update::AudioOutputLost => crate::ui_system_notices::sound_output_lost(app),
        Update::AudioOutputBack => crate::ui_system_notices::sound_output_back(app),
        // What the person just did is answered here (D148).
        Update::PlayUnheard => {
            crate::ui_overlays::show_notice(app, crate::ui_notices::audio_unavailable_message());
        }
        // The folder of a song whose drive has not answered is named in a notice of the window.
        Update::DriveNotAnswering {
            name,
        } => {
            crate::ui_overlays::show_notice(
                app,
                &crate::ui_notices::folder_not_answering_message(name),
            );
        }
        // A chosen file that cannot be opened: the row is marked and the window says so (D148).
        Update::TapUnplayable(path) => {
            {
                let mut state = write_screen();
                // `.clone()` copies the path into the set of marked rows.
                state.unplayable.insert(path.clone());
            }
            project(app);
            crate::ui_overlays::show_notice(
                app,
                &crate::ui_notices::chosen_file_unplayable_message(path),
            );
        }
        Update::TapNoSound(path) => {
            {
                let mut state = write_screen();
                state.unplayable.insert(path.clone());
            }
            project(app);
            crate::ui_overlays::show_notice(
                app,
                &crate::ui_notices::chosen_file_no_sound_message(path),
            );
        }
        // A chosen file the system denies: the window says so (D148), and no notification is posted.
        Update::TapDenied(path) => {
            crate::ui_overlays::show_notice(app, &crate::ui_notices::denied_file_message(path));
        }
        Update::FileGone {
            path,
            was_playing,
        } => {
            tracing::info!(path = %path.display(), was_playing, "the selected track's file left the folder");
            // A move still under way has not been recorded yet, and its own answer explains the file.
            if crate::ui_files::was_just_trashed(path) || crate::ui_trash::is_being_moved(path) {
                tracing::debug!(path = %path.display(), "the trash message already explains the missing file");
            } else {
                crate::ui_system_notices::file_removed(path, *was_playing);
            }
        }
        Update::Duration(duration) => {
            {
                let mut state = write_screen();
                state.duration = *duration;
            }
            app.set_duration(*duration as f32);
            app.set_duration_text(format_time(*duration).into());
        }
        Update::PlaybackMode(mode) => {
            {
                let mut state = write_screen();
                state.mode = *mode;
            }
            app.set_playback_mode(playback_mode_to_int(*mode));
            crate::ui_state_log::emit(app, "playback-mode");
        }
        Update::KeystoreEvent(_) | Update::LevelsNeedKeyring(_) | Update::AnotherFolderOpened => {
            if matches!(update, Update::AnotherFolderOpened) {
                crate::ui_file_details::cancel_pending();
            }
            crate::keystore_notices::apply_update(app, update);
            return;
        }
        Update::FolderWriteNotice(view) => {
            match view {
                Some(notice) => {
                    app.set_folder_write_notice_settings_line(slint::SharedString::from(
                        notice.settings_line.as_str(),
                    ));
                    app.set_folder_write_notice_help_url(slint::SharedString::from(
                        notice.help_url.as_str(),
                    ));
                }
                None => {
                    app.set_folder_write_notice_settings_line(slint::SharedString::from(""));
                    app.set_folder_write_notice_help_url(slint::SharedString::from(""));
                }
            }
            return;
        }
    }
    crate::keystore_notices::refresh(app);
    // Every engine message ends here with the deck as it now is: the media controls get it (D160).
    crate::media_controls_feed::show(app);
}
