//! What:
//!     `cache_keystore_notices` decides which broken-keystore notice shows and
//!     whether the player may ask the system to unlock the keystore.
//! Why:
//!     Both music player apps must show the same four notices from one shared decision,
//!     with no clock read inside it so tests can move time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A state machine fed by caller events and caller-supplied elapsed time.
//! ```

/// Import the normalized keystore answer each platform produces.
/// What:
///     `Answer` is the four-way keystore result the cache library already uses:
///     `Opened` with the secret,
/// `NeedsYou` for a locked keyring,
/// `Unreachable` when no keystore answered,
/// and `Lost` when the item is missing or wrong.
/// Why:
///     The notice decision reads the same answer the cache library reads,
/// so platform code translates each keystore outcome only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from "./cache_library.ts";
/// ```
use crate::cache_library::Answer;

/// Import the duration type used for caller-supplied elapsed time.
/// What:
///     `Duration` is Rust's non-negative span of time (seconds plus nanoseconds),
///     the sibling of `Instant` (a clock reading) and `SystemTime` (wall time).
/// Why:
///     The decision stores only durations supplied by the caller and reads no clock,
/// so a test advances time without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Durations are plain millisecond numbers in TS.
/// ```
use std::time::Duration;

/// How long a wait or measurement must last before its notice shows.
/// What:
///     `KEYSTORE_NOTICE_DELAY` is 2 seconds,
/// the delay DESIGN 8a chooses so waits up to about a second get no notice and a notice precedes long waits.
/// Why:
///     Both the waiting-for-keyring notice and the measuring-again notice read the same named delay,
/// so a test can sit on either side of its boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const KEYSTORE_NOTICE_DELAY_MS = 2_000;
/// ```
pub const KEYSTORE_NOTICE_DELAY: Duration = Duration::from_secs(2);

/// Which of the four DESIGN 8a notices a decision says is showing.
/// What:
///     `KeystoreNotice` names each notice:
/// waiting for the keyring,
/// measuring again after a generation roll,
/// the last track not reopened,
/// and the settings-only no-keyring line.
/// Why:
///     Callers ask a decision whether a named notice shows without decoding positional booleans,
/// and each variant names the design's notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type KeystoreNotice =
///   | "waitingForKeyring"
///   | "measuringAgain"
///   | "lastTrackNotReopened"
///   | "noKeyring";
/// ```
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum KeystoreNotice {
    /// True peaks wait for the person to unlock the keyring;
    /// the notice has an Unlock button.
    WaitingForKeyring,
    /// A new generation started beside an older one and rows are still being measured after the delay.
    MeasuringAgain,
    /// The launch's reopened folder listed its first album before anything opened the sealed part.
    LastTrackNotReopened,
    /// Settings-only line:
    /// no keystore answered this launch,
    /// so locks alone protect the cache.
    NoKeyring,
}

/// The state of the rows on the current screen.
/// What:
///     `KeystoreScreenRows` is `Waiting` while rows need the sealed store to open,
/// `Measuring` while their true peaks are being measured,
/// and `Measured` once no row waits or measures.
/// Why:
///     The waiting notice and the ask need rows that wait,
/// while the measuring-again notice needs rows still measuring after the delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type KeystoreScreenRows = "waiting" | "measuring" | "measured";
/// ```
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum KeystoreScreenRows {
    /// Rows on screen wait for true peaks because the sealed store is not open.
    Waiting,
    /// Rows on screen are being measured.
    Measuring,
    /// No row on screen is waiting or being measured.
    Measured,
}

/// One thing the app reports to the notice decision.
/// What:
///     `KeystoreNoticeEvent` carries a keystore answer,
/// an open lock,
/// a folder open (including the launch reopening),
/// rows changing on screen,
/// a new generation starting,
/// the secret opening,
/// the first album listing,
/// a dismissed prompt,
/// or a picked track.
/// Why:
///     Every input the DESIGN 8a notices and ask-once rule read arrives as one event,
/// so both apps feed the same machine the same facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreNoticeEvent =
///   | { kind: "keystoreAnswered"; answer: Answer }
///   | { kind: "lockOpened" }
///   | { kind: "folderOpened" }
///   | { kind: "launchFolderReopened" }
///   | { kind: "firstAlbumListed" }
///   | { kind: "rowsChanged"; rows: KeystoreScreenRows }
///   | { kind: "newGenerationStarted"; olderExists: boolean }
///   | { kind: "secretOpened" }
///   | { kind: "promptDismissed" }
///   | { kind: "trackPicked" }
///   | { kind: "lastTrackStayedSealed" };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeystoreNoticeEvent {
    /// The platform keystore gave its answer for this open or a retry.
    KeystoreAnswered(
        /// Normalized answer from the platform's keystore adapter.
        Answer,
    ),
    /// A folder's time or Opus lock opened the library secret.
    LockOpened,
    /// A folder was opened,
    /// or another folder replaced the one on screen.
    FolderOpened,
    /// The launch reopened the saved folder;
    /// also starts a folder open.
    LaunchFolderReopened,
    /// The launch's reopened folder listed its first album.
    FirstAlbumListed,
    /// The rows on the current screen changed state.
    RowsChanged(
        /// New state of the rows on screen.
        KeystoreScreenRows,
    ),
    /// A new store generation started,
    /// with whether an older one exists beside it.
    NewGenerationStarted {
        /// Whether an older generation is retained beside the new one.
        older_exists: bool,
    },
    /// The library secret opened by a route other than a lock or keystore answer.
    SecretOpened,
    /// The person dismissed the system's keystore prompt.
    PromptDismissed,
    /// The person picked a track on screen.
    TrackPicked,
    /// The launch's reopened folder is listed and the last track,
    /// whose name is kept sealed,
    /// did not come back.
    /// The caller has seen that itself,
    /// so no other fact about the store takes the line back.
    LastTrackStayedSealed,
}

/// What shows after one decision and whether the player may ask the system.
/// What:
///     `KeystoreNoticeDecision` carries one flag per notice and the
///     `may_ask_unlock` permission for the system's own unlock prompt.
/// Why:
///     A screen reads the flag it needs and the player asks the system exactly
///     when the shared decision grants permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeystoreNoticeDecision = {
///   waitingForKeyring: boolean;
///   measuringAgain: boolean;
///   lastTrackNotReopened: boolean;
///   noKeyring: boolean;
///   mayAskUnlock: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
pub struct KeystoreNoticeDecision {
    /// The waiting-for-keyring notice shows.
    pub waiting_for_keyring: bool,
    /// The measuring-again notice shows.
    pub measuring_again: bool,
    /// The last-track-not-reopened line shows.
    pub last_track_not_reopened: bool,
    /// The settings-only no-keyring notice shows.
    pub no_keyring: bool,
    /// The player may trigger the system's unlock prompt once.
    pub may_ask_unlock: bool,
}

/// Methods on a decided set of notices and ask permission.
/// What:
///     `impl KeystoreNoticeDecision` groups the query methods on a decision.
/// Why:
///     Callers query a decided value by notice name without matching fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeystoreNoticeDecision { shows(notice: KeystoreNotice): boolean { ... } }
/// ```
impl KeystoreNoticeDecision {
    /// Whether the named notice shows in this decision.
    /// What:
    ///     `shows` maps each `KeystoreNotice` variant to the matching flag.
    /// Why:
    ///     Callers that hold a `KeystoreNotice` avoid duplicating the flag mapping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shows(notice: KeystoreNotice): boolean {
    ///   return this[notice];
    /// }
    /// ```
    pub fn shows(
        &self,
        notice: KeystoreNotice,
    ) -> bool {
        return match notice {
            KeystoreNotice::WaitingForKeyring => self.waiting_for_keyring,
            KeystoreNotice::MeasuringAgain => self.measuring_again,
            KeystoreNotice::LastTrackNotReopened => self.last_track_not_reopened,
            KeystoreNotice::NoKeyring => self.no_keyring,
        };
    }
}

/// The state machine deciding the keystore notices and the ask-once permission.
/// What:
///     `KeystoreNoticeDecider` remembers one launch's keystore answer,
/// folder times,
/// screen rows,
/// generation start,
/// launch-reopen state,
/// dismissal and once-per-launch flags.
/// Why:
///     Each app creates one at launch and feeds it events with elapsed time;
///     the state remembers the delays,
/// one-shot rules and latch conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeystoreNoticeDecider {
///   observe(event: KeystoreNoticeEvent, now: Duration): KeystoreNoticeDecision;
///   decide(now: Duration): KeystoreNoticeDecision;
/// }
/// ```
#[derive(Clone, Debug)]
pub struct KeystoreNoticeDecider {
    /// Whether any keystore answer other than `Unreachable` arrived this launch.
    keystore_answered: bool,
    /// Whether the latest keystore answer needs the person to unlock it.
    keystore_needs_you: bool,
    /// Whether a lock already opened the current folder against the keystore answer.
    lock_opened_at_open: bool,
    /// Whether the library secret opened this launch.
    secret_opened: bool,
    /// When the current folder opened,
    /// if a folder opened yet.
    folder_opened_at: Option<Duration>,
    /// The state of the rows currently on screen.
    rows: KeystoreScreenRows,
    /// Whether the waiting-for-keyring notice is latched on.
    waiting_notice_shown: bool,
    /// When a new generation started beside an older one,
    /// if one did.
    generation_started_at: Option<Duration>,
    /// Whether the measuring-again notice is latched on.
    measuring_notice_shown: bool,
    /// Whether the once-per-launch measuring-again notice has already shown.
    measuring_again_used: bool,
    /// Whether the launch reopened the saved folder.
    launch_folder_reopened: bool,
    /// Whether the launch's reopened folder already listed its first album.
    first_album_listed: bool,
    /// Whether the last-track-not-reopened line is latched on.
    last_track_notice_shown: bool,
    /// Whether no keystore answered this launch so far.
    no_keyring_notice: bool,
    /// Whether the system unlock ask was granted once this launch.
    ask_used: bool,
    /// Whether the person dismissed the system's prompt this launch.
    ask_dismissed: bool,
}

/// Methods on the per-launch keystore notice decision state.
/// What:
///     `impl KeystoreNoticeDecider` groups construction,
/// event observation,
///     evaluation,
/// and the private folder-open transition.
/// Why:
///     Apps construct one decider per launch and drive it through these methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeystoreNoticeDecider { observe(...); decide(...); }
/// ```
impl KeystoreNoticeDecider {
    /// Create a fresh per-launch decider with every notice and the ask unused.
    /// What:
    ///     `new` makes a decider whose screen starts with no waiting or
    ///     measuring rows and whose keystore has not answered yet.
    /// Why:
    ///     A launch starts with no notice shown and its one auto-ask still available.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): KeystoreNoticeDecider { return new KeystoreNoticeDecider(); }
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }

    /// Apply one event at `now` and return the resulting decision.
    /// What:
    ///     `observe` updates the launch state from `event` and then runs the same latched evaluation as `decide`,
    /// with elapsed time `now`.
    /// Why:
    ///     Apps report one fact and immediately learn which notices show and
    ///     whether they may ask the system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observe(event: KeystoreNoticeEvent, now: Duration): KeystoreNoticeDecision {
    ///   this.apply(event, now);
    ///   return this.decide(now);
    /// }
    /// ```
    pub fn observe(
        &mut self,
        event: KeystoreNoticeEvent,
        now: Duration,
    ) -> KeystoreNoticeDecision {
        match event {
            KeystoreNoticeEvent::KeystoreAnswered(answer) => {
                match answer {
                    Answer::Opened(_) => {
                        self.keystore_answered = true;
                        self.no_keyring_notice = false;
                        self.keystore_needs_you = false;
                        self.secret_opened = true;
                        self.waiting_notice_shown = false;
                    }
                    Answer::NeedsYou => {
                        self.keystore_answered = true;
                        self.no_keyring_notice = false;
                        self.keystore_needs_you = true;
                    }
                    Answer::Unreachable => {
                        if !self.keystore_answered {
                            self.no_keyring_notice = true;
                        }
                        self.keystore_needs_you = false;
                        self.waiting_notice_shown = false;
                    }
                    Answer::Lost => {
                        self.keystore_answered = true;
                        self.no_keyring_notice = false;
                        self.keystore_needs_you = false;
                        self.waiting_notice_shown = false;
                    }
                }
            }
            KeystoreNoticeEvent::LockOpened => {
                self.lock_opened_at_open = true;
                self.secret_opened = true;
                self.waiting_notice_shown = false;
            }
            KeystoreNoticeEvent::FolderOpened => {
                self.open_folder(now);
            }
            KeystoreNoticeEvent::LaunchFolderReopened => {
                self.launch_folder_reopened = true;
                self.open_folder(now);
            }
            KeystoreNoticeEvent::FirstAlbumListed => {
                if !self.first_album_listed {
                    self.first_album_listed = true;
                    if self.launch_folder_reopened && !self.secret_opened {
                        self.last_track_notice_shown = true;
                    }
                }
            }
            KeystoreNoticeEvent::RowsChanged(rows) => {
                self.rows = rows;
                if rows == KeystoreScreenRows::Measured {
                    self.measuring_notice_shown = false;
                    self.generation_started_at = None;
                }
            }
            KeystoreNoticeEvent::NewGenerationStarted {
                older_exists,
            } => {
                if older_exists {
                    self.generation_started_at = Some(now);
                } else {
                    self.generation_started_at = None;
                }
            }
            KeystoreNoticeEvent::SecretOpened => {
                self.secret_opened = true;
                self.waiting_notice_shown = false;
            }
            KeystoreNoticeEvent::PromptDismissed => {
                self.ask_dismissed = true;
                self.ask_used = true;
            }
            KeystoreNoticeEvent::TrackPicked => {
                self.last_track_notice_shown = false;
            }
            KeystoreNoticeEvent::LastTrackStayedSealed => {
                if self.launch_folder_reopened {
                    self.last_track_notice_shown = true;
                }
            }
        }
        return self.decide(now);
    }

    /// Re-evaluate the notices and the ask permission at `now`.
    /// What:
    ///     `decide` latches a notice on once its time and state conditions hold,
    /// clears the latching ones whose gone event arrived,
    /// and grants the system ask once when its conditions hold.
    /// Why:
    ///     A caller can call it on a timer without a new event,
    /// and the ask is consumed exactly once so the player does not prompt the person twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decide(now: Duration): KeystoreNoticeDecision { /* evaluate latches */ }
    /// ```
    pub fn decide(
        &mut self,
        now: Duration,
    ) -> KeystoreNoticeDecision {
        if !self.waiting_notice_shown
            && self.keystore_needs_you
            && !self.lock_opened_at_open
            && !self.secret_opened
            && self.rows == KeystoreScreenRows::Waiting
            && let Some(opened_at) = self.folder_opened_at
            && now.saturating_sub(opened_at) >= KEYSTORE_NOTICE_DELAY
        {
            self.waiting_notice_shown = true;
        }
        if !self.measuring_notice_shown
            && !self.measuring_again_used
            && let Some(started_at) = self.generation_started_at
            && self.rows == KeystoreScreenRows::Measuring
            && now.saturating_sub(started_at) >= KEYSTORE_NOTICE_DELAY
        {
            self.measuring_notice_shown = true;
            self.measuring_again_used = true;
        }
        let may_ask_unlock = self.keystore_needs_you
            && !self.lock_opened_at_open
            && !self.secret_opened
            && self.folder_opened_at.is_some()
            && self.rows == KeystoreScreenRows::Waiting
            && !self.ask_used
            && !self.ask_dismissed;
        if may_ask_unlock {
            self.ask_used = true;
        }
        return KeystoreNoticeDecision {
            waiting_for_keyring: self.waiting_notice_shown,
            measuring_again: self.measuring_notice_shown,
            last_track_not_reopened: self.last_track_notice_shown,
            no_keyring: self.no_keyring_notice,
            may_ask_unlock,
        };
    }

    /// Record that a folder opened at `at`,
    /// clearing the waiting notice and its lock flag.
    /// What:
    ///     `open_folder` restarts the waiting notice's 2-second anchor,
    /// forgets whether a lock opened for the previous folder,
    /// and latches the waiting notice off because another folder replaced the old one.
    /// Why:
    ///     The waiting notice says rows in this folder wait and goes when another folder opens,
    /// so a new folder starts its own wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private openFolder(at: Duration): void {
    ///   this.folderOpenedAt = at; this.lockOpenedAtOpen = false; this.waitingNoticeShown = false;
    /// }
    /// ```
    fn open_folder(
        &mut self,
        at: Duration,
    ) {
        self.folder_opened_at = Some(at);
        self.lock_opened_at_open = false;
        self.waiting_notice_shown = false;
    }
}

/// Declare `Default` through the same all-clear launch state as `new`.
/// What:
///     `impl Default for KeystoreNoticeDecider` returns `Self::new()`,
/// whose state is the derived all-clear state.
/// Why:
///     Callers that build state generically (`Default::default`) get the same
///     fresh launch state as an explicit `new` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fresh = new KeystoreNoticeDecider();
/// ```
impl Default for KeystoreNoticeDecider {
    /// Build the fresh all-clear decider.
    /// What:
    ///     `default` returns the derived value with every flag false and no folder,
    /// secret or generation started.
    /// Why:
    ///     It gives `new` one source of truth and satisfies generic callers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return {}; // all fields false/undefined
    /// ```
    fn default() -> Self {
        return Self {
            keystore_answered: false,
            keystore_needs_you: false,
            lock_opened_at_open: false,
            secret_opened: false,
            folder_opened_at: None,
            rows: KeystoreScreenRows::Measured,
            waiting_notice_shown: false,
            generation_started_at: None,
            measuring_notice_shown: false,
            measuring_again_used: false,
            launch_folder_reopened: false,
            first_album_listed: false,
            last_track_notice_shown: false,
            no_keyring_notice: false,
            ask_used: false,
            ask_dismissed: false,
        };
    }
}

/// Register this module's unit tests from its sidecar test file.
/// What:
///     `#[cfg(test)]` and `#[path = "cache_keystore_notices_tests.rs"]` load
///     the test-only child module from a sibling file.
/// Why:
///     Sidecar tests stay out of this file's code-line budget and reach private
///     decision state without expanding the public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (test) import "./cache_keystore_notices_tests.ts";
/// ```
#[cfg(test)]
#[path = "cache_keystore_notices_tests.rs"]
mod tests;
