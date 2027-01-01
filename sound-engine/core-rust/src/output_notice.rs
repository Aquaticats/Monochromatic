//! What the output keeper tells its caller after one call,
//! and whether a paused player keeps trying to open an output.

/// What:
///     `pub enum PausedOutput { KeepTrying, TryOnce }` says how often a player that is not playing
///     tries to open an output again while a stretch without one runs.
/// Why:
///     The desktop player keeps trying on its pauses up to one minute
///     (`package/music-player/desktop-app/src/controller_lost_output.rs`);
///     the Android player tries once and then waits for a play
///     (`package/music-player/android-app/rust/src/engine_worker_lost_output.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PausedOutput = "keepTrying" | "tryOnce";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PausedOutput {
    /// A paused player keeps trying when the recovery's wait is over.
    KeepTrying,
    /// A paused player tries only while no attempt was refused yet.
    TryOnce,
}

/// What:
///     `pub enum OutputNotice` is one thing the player must do or tell after a keeper call.
///     It is returned on the same thread;
///     it is not sent to another thread.
/// Why:
///     The keeper names nothing of the window's `Update`,
///     so the player maps each notice to its own report or action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutputNotice =
///   | { kind: "pauseForPulledOut" }
///   | { kind: "lost" }
///   | { kind: "back" }
///   | { kind: "told"; asked: boolean; reason: string }
///   | { kind: "ringProducerGone" };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum OutputNotice {
    /// The plug was pulled while playing:
    /// pause the player.
    PauseForPulledOut,
    /// The output was lost:
    /// tell the window it is gone.
    Lost,
    /// An opened output now takes samples:
    /// tell the window it is back.
    Back,
    /// A person must be told about the missing output now.
    /// `asked` is true when a play,
    /// seek or load caused this telling.
    Told {
        /// Whether a play,
        /// seek or load asked for the output.
        asked: bool,
        /// Why the output could not be opened.
        reason: String,
    },
    /// No opener is known,
    /// so the player's ring write end must be dropped.
    RingProducerGone,
}
