//! The desktop app's wrapper around the shared keystore notice decision,
//! and the app's own wording and screen-row classification.
//!
//! What:
//! `AppKeystoreNotices` owns one `KeystoreNoticeDecider`,
//! forwards every event and the caller's elapsed time to it,
//! and remembers whether the sealed store has opened for classifying rows;
//! `screen_rows` classifies the rows on the current page;
//! `notice_text` and `settings_notice_text` word the four notices with the platform's keystore word.
//! Why:
//! the rule of which notice shows and when lives only in `truepeak_core`,
//! while the desktop app owns its wording and the rows it can see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class AppKeystoreNotices { observe(event, now): Decision; decide(now): Decision; }
//! const screenRows = (state: ScreenState, storeOpen: boolean): KeystoreScreenRows => ...;
//! const noticeText = (notice: KeystoreNotice): string => ...;
//! ```

/// Import the decision type,
/// notice names,
/// events and screen-row states from the shared crate.
/// What:
///     These are `truepeak_core`'s notice decision vocabulary:
///     `KeystoreNoticeDecider` holds the rule,
///     `KeystoreNoticeEvent` is one fact,
///     `KeystoreNotice` names each notice and `KeystoreScreenRows` classifies rows.
/// Why:
///     the app must ask the shared decider for every decision and hold no second copy of the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeystoreNoticeDecider, type KeystoreNoticeEvent, type KeystoreNoticeDecision } from "truepeak-core";
/// ```
use truepeak_core::{
    KeystoreNotice,
    KeystoreNoticeDecider,
    KeystoreNoticeDecision,
    KeystoreNoticeEvent,
    KeystoreScreenRows,
};
/// Import the answer variant that means the keystore gave the library secret.
/// What:
///     `KeystoreAnswer` is the four-way keystore answer,
/// whose `Opened` variant carries the secret.
/// Why:
///     an `Opened` answer means the sealed store can be read from this moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeystoreAnswer } from "truepeak-core";
/// ```
use truepeak_core::KeystoreAnswer as Answer;
/// Import the result of the system's unlock prompt,
/// which the failure wording reads.
use music_player::peakcache::keystore::KeystorePromptResult;
/// Import the screen state whose selected page's rows are classified.
/// What:
///     `ScreenState` holds the paths,
/// measures and unplayable marks the window currently has.
/// Why:
///     the rows on the selected page are the ones a waiting or measuring notice is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenState } from "./ui_screen_view";
/// ```
use crate::ui_screen_view::ScreenState;

/// What:
///     `AppKeystoreNotices` holds one launch's shared decider plus the app facts that classify rows.
/// Why:
///     the window needs one owner of the decider state and the sealed-store state,
///     without copying any shown-when or gone-when rule out of `truepeak_core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AppKeystoreNotices {
///   private decider = new KeystoreNoticeDecider();
///   private decision: KeystoreNoticeDecision = allClear;
///   private storeOpen = false;
///   private rows: KeystoreScreenRows = "measured";
/// }
/// ```
#[derive(Clone, Debug)]
pub(crate) struct AppKeystoreNotices {
    /// The shared decider that owns every notice and ask-once rule.
    decider: KeystoreNoticeDecider,
    /// The most recent decision the shared decider returned.
    decision: KeystoreNoticeDecision,
    /// Whether a lock,
    /// keystore answer or new generation opened the sealed store this launch.
    store_open: bool,
    /// The screen-row state last reported to the decider.
    rows: KeystoreScreenRows,
    /// Whether the open folder's levels go through the private cache,
    /// which is what a keyring is for.
    levels_need_keyring: bool,
}

/// Methods of `AppKeystoreNotices`.
impl AppKeystoreNotices {
    /// What:
    ///     `new` builds the launch state with the decider fresh,
    ///     no store opened and rows measured.
    /// Why:
    ///     a launch starts with no notice and no sealed store open,
    ///     which also gives the decider its all-clear starting rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): AppKeystoreNotices {
    ///   return { decider: new KeystoreNoticeDecider(), decision: allClear, storeOpen: false, rows: "measured" };
    /// }
    /// ```
    pub(crate) fn new() -> Self {
        return Self {
            decider: KeystoreNoticeDecider::new(),
            decision: KeystoreNoticeDecision::default(),
            store_open: false,
            rows: KeystoreScreenRows::Measured,
            // Until the controller says otherwise, a locked keyring holds the levels back.
            levels_need_keyring: true,
        };
    }

    /// What:
    ///     `observe` records the app-store fact an event carries and asks the shared decider for a decision at `now`.
    /// Why:
    ///     the app must give the decider every fact and its clock without deciding the notices itself;
    ///     it leaves the notice rules wholly to the decider.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observe(event: KeystoreNoticeEvent, now: Duration): KeystoreNoticeDecision {
    ///   this.rememberStoreOpen(event);
    ///   this.decision = this.decider.observe(event, now);
    ///   return this.decision;
    /// }
    /// ```
    pub(crate) fn observe(
        &mut self,
        event: KeystoreNoticeEvent,
        now: std::time::Duration,
    ) -> KeystoreNoticeDecision {
        self.remember_store_open(event);
        self.decision = self.decider.observe(event, now);
        // `may_ask_unlock` needs waiting rows, which a folder that needs no keyring never reports.
        return self.decision();
    }

    /// What:
    ///     `decide` asks the shared decider to re-evaluate at `now` without a new event.
    /// Why:
    ///     the two notices with a delay appear on a timer when no further event arrives at their boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decide(now: Duration): KeystoreNoticeDecision {
    ///   this.decision = this.decider.decide(now);
    ///   return this.decision;
    /// }
    /// ```
    pub(crate) fn decide(
        &mut self,
        now: std::time::Duration,
    ) -> KeystoreNoticeDecision {
        self.decision = self.decider.decide(now);
        return self.decision();
    }

    /// What:
    ///     `decision` returns the last decision without running the decider again.
    /// Why:
    ///     the projection reads the current notice flags on every redraw without advancing the latches.
    pub(crate) fn decision(&self) -> KeystoreNoticeDecision {
        let mut decision = self.decision;
        // The decider keeps a shown waiting notice until another folder opens;
        // a folder that stops needing the keyring while it is open takes it down here.
        decision.waiting_for_keyring &= self.levels_need_keyring;
        return decision;
    }

    /// What:
    ///     `levels_need_keyring` tells whether the open folder's levels go through the private cache.
    /// Why:
    ///     a folder that holds its levels itself waits for no keyring and measures nothing again for one.
    pub(crate) fn levels_need_keyring(&self) -> bool {
        return self.levels_need_keyring;
    }

    /// What:
    ///     `set_levels_need_keyring` records what the controller said about the open folder.
    /// Why:
    ///     the row classification and both keyring notices read it.
    pub(crate) fn set_levels_need_keyring(
        &mut self,
        needed: bool,
    ) {
        self.levels_need_keyring = needed;
    }

    /// What:
    ///     `store_open` tells whether an opened secret or a new generation made the sealed store readable.
    /// Why:
    ///     the screen-row classification needs that app fact to tell waiting rows from measuring rows.
    pub(crate) fn store_open(&self) -> bool {
        return self.store_open;
    }

    /// What:
    ///     `rows` returns the row classification last sent to the decider.
    /// Why:
    ///     the binding sends `RowsChanged` only when the classification changes.
    pub(crate) fn rows(&self) -> KeystoreScreenRows {
        return self.rows;
    }

    /// What:
    ///     `set_rows` updates the remembered row classification after the binding observes a change.
    /// Why:
    ///     a repeated classification must not reset anything inside the shared decider.
    pub(crate) fn set_rows(
        &mut self,
        rows: KeystoreScreenRows,
    ) {
        self.rows = rows;
    }

    /// Record whether `event` says the sealed store opened.
    /// What:
    ///     `remember_store_open` sets `store_open` true for an opened keystore answer,
    ///     a lock opening,
    ///     another secret opening,
    ///     or a new generation opening a fresh store.
    /// Why:
    ///     once open the library stays open for the launch,
    ///     so later rows that still lack peaks are being measured rather than waiting for a secret.
    fn remember_store_open(
        &mut self,
        event: KeystoreNoticeEvent,
    ) {
        match event {
            KeystoreNoticeEvent::KeystoreAnswered(Answer::Opened(_))
            | KeystoreNoticeEvent::LockOpened
            | KeystoreNoticeEvent::SecretOpened
            | KeystoreNoticeEvent::NewGenerationStarted {
                ..
            } => {
                self.store_open = true;
            }
            _ => {}
        }
    }
}

/// What:
///     `screen_rows` classifies the rows of the selected page as waiting,
///     measuring or measured.
/// Why:
///     a row waits while its exact peak is unknown and the sealed store is not open,
///     measures while its exact peak is unknown and the store is open,
///     and counts as measured once every on-screen row has an exact peak or is already marked unplayable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function screenRows(state: ScreenState, storeOpen: boolean): KeystoreScreenRows {
///   const indices = state.selectedPageScopeIndices();
///   if (indices.length === 0) return "measured";
///   for (const index of indices) {
///     const path = state.paths[index];
///     const measure = state.measures.get(path);
///     if (measure && measure.peakExact && measure.peakDbtp != null) continue;
///     if (state.unplayable.has(path)) continue;
///     return storeOpen ? "measuring" : "waiting";
///   }
///   return "measured";
/// }
/// ```
pub(crate) fn screen_rows(
    state: &ScreenState,
    store_open: bool,
) -> KeystoreScreenRows {
    let indices: Vec<usize> = state.selected_page_scope_indices();
    if indices.is_empty() {
        return KeystoreScreenRows::Measured;
    }
    for index in indices {
        let Some(path) = state.paths.get(index) else {
            continue;
        };
        let has_exact_peak = match state.measures.get(path) {
            Some(measure) => measure.peak_exact && measure.peak_dbtp.is_some(),
            None => false,
        };
        if has_exact_peak {
            continue;
        }
        if state.unplayable.contains(path) {
            continue;
        }
        if store_open {
            return KeystoreScreenRows::Measuring;
        }
        return KeystoreScreenRows::Waiting;
    }
    return KeystoreScreenRows::Measured;
}

/// What:
///     `keystore_word` names the platform's own keystore for the notice text.
/// Why:
///     the design says "keyring" but macOS calls its store the keychain and Windows ties it to the sign-in;
///     the notice must use each platform's own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keystoreWord = (): string =>
///   process.platform === "darwin" ? "keychain" :
///   process.platform === "win32" ? "Windows sign-in" : "keyring";
/// ```
pub(crate) fn keystore_word() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        return "keyring";
    }
    #[cfg(target_os = "macos")]
    {
        return "keychain";
    }
    #[cfg(target_os = "windows")]
    {
        return "Windows sign-in";
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        return "keystore";
    }
}

/// What:
/// `unlock_failure_text` words an unlock that did not open the keyring,
/// or `None` when it did.
///     `Option<String>` is a text or nothing.
/// Why:
/// a lost secret is no failure of the unlock:
/// the keyring opened and the measuring starts again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unlockFailureText = (outcome: KeystorePromptResult): string | undefined => ...;
/// ```
pub(crate) fn unlock_failure_text(outcome: KeystorePromptResult) -> Option<String> {
    let word = keystore_word();
    // `match` picks by the kind of outcome.
    return match outcome {
        // `Some` is the present case; `|` means either pattern.
        KeystorePromptResult::Dismissed
        | KeystorePromptResult::Answered(Answer::NeedsYou) => {
            Some(format!("Your {word} is still locked"))
        }
        KeystorePromptResult::Answered(Answer::Unreachable) => {
            Some(format!("Your {word} isn't answering"))
        }
        // `None` is the absent case.
        KeystorePromptResult::Answered(Answer::Opened(_) | Answer::Lost) => None,
    };
}

/// What:
///     `notice_text` gives the design's wording for one notice with this platform's keystore word.
/// Why:
///     both the overlay and the Settings line show the design's notice text,
///     with the platform's own name for its keystore instead of a word that is wrong there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeText(notice: KeystoreNotice): string {
///   const word = keystoreWord();
///   switch (notice) {
///     case WaitingForKeyring: return `True peaks here are waiting for your ${word}`;
///     case MeasuringAgain: return `Measuring again: your ${word} isn't answering, so earlier results can't be read yet`;
///     case LastTrackNotReopened: return "The last track couldn't be reopened";
///     case NoKeyring: return `No ${word}, so the cache is protected only by your music files' sizes and times`;
///   }
/// }
/// ```
pub(crate) fn notice_text(notice: KeystoreNotice) -> String {
    let word: &str = keystore_word();
    return match notice {
        KeystoreNotice::WaitingForKeyring => {
            format!("True peaks here are waiting for your {word}")
        }
        KeystoreNotice::MeasuringAgain => {
            format!(
                "Measuring again: your {word} isn't answering, so earlier results can't be read yet"
            )
        }
        KeystoreNotice::LastTrackNotReopened => {
            "The last track couldn't be reopened".to_string()
        }
        KeystoreNotice::NoKeyring => {
            #[cfg(target_os = "windows")]
            {
                return "No Windows sign-in protection, so the cache is protected only by your music files' sizes and times".to_string();
            }
            #[cfg(not(target_os = "windows"))]
            {
                return format!(
                    "No {word}, so the cache is protected only by your music files' sizes and times"
                );
            }
        }
    };
}

/// What:
///     `settings_notice_text` gives the Settings-only notice's line,
///     or empty when it does not show.
/// Why:
///     the no-keystore notice belongs in Settings alone and is not an overlay item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsNoticeText = (decision: KeystoreNoticeDecision): string =>
///   decision.no_keyring ? noticeText("noKeyring") : "";
/// ```
pub(crate) fn settings_notice_text(decision: KeystoreNoticeDecision) -> String {
    if !decision.no_keyring {
        return String::new();
    }
    return notice_text(KeystoreNotice::NoKeyring);
}
