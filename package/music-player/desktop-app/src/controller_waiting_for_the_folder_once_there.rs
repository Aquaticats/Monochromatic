//! What the controller does once a folder it waits for answers.

/// Import the owned path type the saved folder is kept in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What happens once the folder answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OnceThere = { restore: { position: number } } | { open: { play: boolean } };
/// ```
pub(super) enum OnceThere {
    /// Go back to the saved track and position,
    /// paused.
    Restore {
        /// The saved folder,
        /// when a player had one:
        /// the drive may bring it back under another path.
        saved_root: Option<PathBuf>,
        /// Saved position in seconds.
        position: f64,
    },
    /// Open a folder that was chosen and may not be read yet.
    Open {
        /// Whether to start playing.
        play: bool,
    },
    /// Open what was named from outside,
    /// which is a visit (D171).
    Visit {
        /// Whether `--start-playing` was given.
        start_playing: bool,
        /// The `Auto-play on select` setting.
        auto_play: bool,
    },
    /// Take up the open folder again,
    /// which went away while the player ran.
    Rejoin,
}
