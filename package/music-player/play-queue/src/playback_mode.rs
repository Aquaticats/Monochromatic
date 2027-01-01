//! The playback order shared by the desktop and Android music players.
//!
//! What:
//! `PlaybackMode` is the one four-state choice that decides natural completion,
//! manual transport scope,
//! ordering and saved state;
//! its stored names are the strings both apps write.
//! Why:
//! the desktop and Android players both keep one value instead of separate shuffle and repeat flags,
//! and Android's stored names must match the desktop's JSON names so a mode moves between them.

/// What:
///      `pub enum PlaybackMode` declares four fieldless variants.
/// Why:
///       One value controls completion,
///  ordering,
///  scope,
///  UI selection,
///  and saved state,
///  replacing independent shuffle and repeat fields.
///  UniFFI exports it as the Kotlin enum `PlaybackMode` when the `uniffi` feature is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaybackMode = "repeat" | "in_order" | "shuffle_page" | "shuffle_all";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum PlaybackMode {
    /// Replays the current track after natural completion.
    Repeat,
    /// Plays the displayed page in order and stops after its last track (D2);
    /// a manual Next wraps to the start.
    #[default]
    InOrder,
    /// Shuffles the displayed page without replacement in repeated cycles.
    ShufflePage,
    /// Shuffles the complete library without replacement in repeated cycles.
    ShuffleAll,
}

/// Reading and writing the stored names of the modes.
impl PlaybackMode {
    /// The name written to a session file or device preferences.
    pub const fn stored_name(self) -> &'static str {
        // What: match the chosen mode to the text both apps already store.
        // Why:  a rename of a Rust variant must not rename a saved file's field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self === "repeat" ? "repeat" : self === "in_order" ? "in_order" : self === "shuffle_page" ? "shuffle_page" : "shuffle_all";
        // ```
        return match self {
            PlaybackMode::Repeat => "repeat",
            PlaybackMode::InOrder => "in_order",
            PlaybackMode::ShufflePage => "shuffle_page",
            PlaybackMode::ShuffleAll => "shuffle_all",
        };
    }

    /// The mode a stored name stands for;
    /// an unknown or empty name gives In order.
    pub fn from_stored_name(name: &str) -> PlaybackMode {
        // What: match each known stored string and fall back to In order.
        // Why:  an older or newer app's unknown mode must still open the player safely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return names.find(mode => mode === name) ?? "in_order";
        // ```
        return match name {
            "repeat" => PlaybackMode::Repeat,
            "shuffle_page" => PlaybackMode::ShufflePage,
            "shuffle_all" => PlaybackMode::ShuffleAll,
            "in_order" => PlaybackMode::InOrder,
            _ => PlaybackMode::InOrder,
        };
    }
}

/// What:
///     `#[cfg(test)] #[path = "playback_mode_tests.rs"] mod tests;` declares the test-only sibling module.
/// Why:
///     the stored names and the unknown-name fallback are checked beside the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // playbackMode.unit.test.ts
/// ```
#[cfg(test)]
#[path = "playback_mode_tests.rs"]
mod tests;
