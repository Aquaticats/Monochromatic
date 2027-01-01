//! What the trash tells the engine:
//! a rescan after a move when opened songs are showing,
//! and the restored paths of an Undo so the engine can choose the song again (D209).

/// Import the borrowed path type.
/// What:
///     `Path` is a read-only view of a file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Both messages only read the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
///     its sibling `Path` only borrows them.
/// Why:
///     The command keeps the paths after this call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// Import this thread's trash state,
/// which holds the engine's command sender.
/// What:
///     `state_cell` answers the window thread's trash state.
/// Why:
///     The commands leave through the sender `wire` put there.
use super::state_cell;

/// Ask the engine to rescan when an opened-songs list is showing.
/// Why:
/// a move leaves the list and an Undo brings the song back at its remembered place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askTheEngineToRefreshOpenedSongs(): void { if (state.openedSongs) commands?.send({ kind: "rescan" }); }
/// ```
pub(super) fn ask_the_engine_to_refresh_opened_songs() {
    if !crate::ui_screen::read_screen().opened_songs {
        return;
    }
    let sender: Option<music_player::engine::CommandSender> =
        state_cell().borrow().commands.clone();
    if let Some(commands) = sender {
        commands.send(music_player::command::Command::Rescan);
    }
}

/// Tell the engine Undo put a file back,
/// naming both paths.
/// Why:
/// the engine chooses the song again at the second where it stopped,
/// and the restored path lets it choose the row under the new name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellTheEngineTheFileIsBack(trashed: string, restored: string): void { commands?.send({ kind: "restoredFromTrash", trashed, restored }); }
/// ```
pub(super) fn tell_the_engine_the_file_is_back(
    trashed: &Path,
    restored: &Path,
) {
    let sender: Option<music_player::engine::CommandSender> =
        state_cell().borrow().commands.clone();
    if let Some(commands) = sender {
        commands.send(music_player::command::Command::RestoredFromTrash {
            trashed: trashed.to_path_buf(),
            restored: PathBuf::from(restored),
        });
    }
}
