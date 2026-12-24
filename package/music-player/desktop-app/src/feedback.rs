//! Transient feedback queue,
//!  ported from `FeedbackQueue.kt`.
//!
//! `FeedbackQueue` is an immutable set of visible messages.
//!  Every transition returns a new queue and leaves the old one unchanged.
//!  The caller supplies the clock,
//!  so the queue never reads time and expiry stays deterministic.
//!
//! Kotlin throws `IllegalArgumentException` for invalid input.
//!  Here the same checks return a `FeedbackError` whose `Display` keeps the Kotlin message text.

/// What:
///      `pub const FEEDBACK_ERROR_DURATION_MS` is the default visible time of an error,
///  in milliseconds.
/// Why:
///      The accepted study used the Short snackbar duration,
///  which is 4000 ms before any platform adjustment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEEDBACK_ERROR_DURATION_MS = 4000;
/// ```
pub const FEEDBACK_ERROR_DURATION_MS: i64 = 4_000;

/// What:
///      `pub const FEEDBACK_UNDO_DURATION_MS` is the default visible time of Undo,
///  in milliseconds.
/// Why:
///      The study showed the Undo message with the same Short duration as the error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEEDBACK_UNDO_DURATION_MS = 4000;
/// ```
pub const FEEDBACK_UNDO_DURATION_MS: i64 = 4_000;

/// What:
///      `pub const FEEDBACK_NOTICE_DURATION_MS` is the default visible time of a notice,
///  in milliseconds.
/// Why:
///      a notice reports a neutral confirmation or status with no action,
///  and uses the same Short duration as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEEDBACK_NOTICE_DURATION_MS = 4000;
/// ```
pub const FEEDBACK_NOTICE_DURATION_MS: i64 = 4_000;

/// What:
///      `pub const FEEDBACK_MAX_DURATION_MS` bounds any caller-supplied visible time,
///  in milliseconds.
/// Why:
///      Feedback is transient,
///  and the bound keeps the expiry sum far from integer overflow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEEDBACK_MAX_DURATION_MS = 60_000;
/// ```
pub const FEEDBACK_MAX_DURATION_MS: i64 = 60_000;

/// What:
///      `pub enum FeedbackKind` declares the three closed kinds of transient feedback.
/// Why:
///      Replacement,
///  ordering,
///  and default duration depend only on which kind a message is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FeedbackKind = "ERROR" | "UNDO" | "NOTICE";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackKind {
    /// A failed operation whose text states the outcome.
    ///  Never offers Undo.
    Error,
    /// A successful reversible operation that offers an Undo action.
    Undo,
    /// A neutral confirmation or status with no action.
    ///  Never replaces an Undo message.
    Notice,
    /// A message that came about by itself and no notification could carry (D148).
    ///  It goes out once,
    ///  so it stands beside every other message instead of taking one's place.
    Unasked,
}

/// Methods of `FeedbackKind`.
impl FeedbackKind {
    /// What:
    ///      `default_duration_ms` returns the visible time used when a show call names none.
    /// Why:
    ///      Each kind keeps its own accepted duration beside the kind itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// defaultDurationMs: number;
    /// ```
    pub fn default_duration_ms(self) -> i64 {
        return match self {
            Self::Error => FEEDBACK_ERROR_DURATION_MS,
            Self::Undo => FEEDBACK_UNDO_DURATION_MS,
            Self::Notice | Self::Unasked => FEEDBACK_NOTICE_DURATION_MS,
        };
    }
}

/// What:
///      `pub enum FeedbackError` is the failure of the message constructor and of `show_for`.
/// Why:
///      Invalid text is rejected at construction,
///  and an out-of-range duration is rejected at show time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FeedbackError extends Error { /* the message text names the failed check */ }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedbackError {
    /// The message id is empty or whitespace only.
    BlankId,
    /// The message text is empty or whitespace only.
    BlankText,
    /// The action label is present but empty or whitespace only.
    BlankActionLabel,
    /// The visible time is outside 1 through `FEEDBACK_MAX_DURATION_MS`.
    DurationOutOfRange {
        /// The rejected visible time in milliseconds.
        duration_ms: i64,
    },
}

/// Display text for `FeedbackError`.
impl std::fmt::Display for FeedbackError {
    /// What:
    ///      `fmt` writes the message for each rejected input,
    ///  using the Kotlin message text.
    /// Why:
    ///      Callers and the tests compare these exact strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string;
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            Self::BlankId => formatter.write_str("Feedback message id must not be blank."),
            Self::BlankText => formatter.write_str("Feedback message text must not be blank."),
            Self::BlankActionLabel => {
                formatter.write_str("Feedback action label must not be blank when present.")
            }
            Self::DurationOutOfRange {
                duration_ms,
            } => write!(
                formatter,
                "Feedback duration must be between 1 and {FEEDBACK_MAX_DURATION_MS} ms, was {duration_ms}."
            ),
        };
    }
}

/// Marks `FeedbackError` as a standard error.
impl std::error::Error for FeedbackError {}

/// What:
///      `pub struct FeedbackMessage` holds one message's stable id,
///  text,
///  kind,
///  and optional action label.
/// Why:
///      The fields are private so that every message passes the checks in `new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FeedbackMessage = { id: string; text: string; kind: FeedbackKind; actionLabel: string | null };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackMessage {
    /// Stable key that identifies the message.
    id: String,
    /// The text the message shows.
    text: String,
    /// Kind that sets the message ranking and styling.
    kind: FeedbackKind,
    /// Label of the optional action,
    ///  or `None` when the message has no action.
    action_label: Option<String>,
}

/// Methods of `FeedbackMessage`.
impl FeedbackMessage {
    /// What:
    ///      `new` builds a message after checking that id,
    ///  text,
    ///  and any action label are not blank.
    /// Why:
    ///      A blank id cannot be dismissed reliably,
    ///  and a blank text would show an empty message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (id.trim() === "") throw new Error("Feedback message id must not be blank.");
    /// ```
    ///
    /// # Errors
    ///
    /// Returns `FeedbackError::BlankId`,
    ///  `BlankText`,
    ///  or `BlankActionLabel` for the first blank field.
    pub fn new(
        id: &str,
        text: &str,
        kind: FeedbackKind,
        action_label: Option<&str>,
    ) -> Result<Self, FeedbackError> {
        if id.trim().is_empty() {
            return Err(FeedbackError::BlankId);
        }
        if text.trim().is_empty() {
            return Err(FeedbackError::BlankText);
        }
        if matches!(action_label, Some(label) if label.trim().is_empty()) {
            return Err(FeedbackError::BlankActionLabel);
        }
        return Ok(Self {
            id: id.to_owned(),
            text: text.to_owned(),
            kind,
            action_label: action_label.map(str::to_owned),
        });
    }

    /// What:
    ///      `id` returns the caller's stable key for this message.
    /// Why:
    ///      Dismissal and action callbacks name the message by this key,
    ///  never by position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub fn id(&self) -> &str {
        return &self.id;
    }

    /// What:
    ///      `text` returns the literal message shown to the user.
    /// Why:
    ///      The text is never shortened by the model,
    ///  so the overlay decides how much to draw.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text: string;
    /// ```
    pub fn text(&self) -> &str {
        return &self.text;
    }

    /// What:
    ///      `kind` returns the kind that selects replacement,
    ///  display order,
    ///  and default visible time.
    /// Why:
    ///      The kind is the only property that decides which messages can be visible together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind: FeedbackKind;
    /// ```
    pub fn kind(&self) -> FeedbackKind {
        return self.kind;
    }

    /// What:
    ///      `action_label` returns the action button text,
    ///  or `None` when the message offers no action.
    /// Why:
    ///      Undo carries its action here,
    ///  and any kind may carry one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// actionLabel: string | null;
    /// ```
    pub fn action_label(&self) -> Option<&str> {
        return self.action_label.as_deref();
    }
}

/// What:
///      `FeedbackEntry` pairs one message with the clock value and duration it was shown with,
///  and whether the user is on it.
/// Why:
///      Expiry needs the show time and the duration,
///  which the public message does not carry,
///  and the stop D8's 2026-12-04 amendment adds lives on the entry so it leaves with the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FeedbackEntry = { message: FeedbackMessage; shownAtMs: number; durationMs: number; held: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
struct FeedbackEntry {
    /// The message this entry holds.
    message: FeedbackMessage,
    /// Time the entry was first shown,
    ///  in milliseconds.
    shown_at_ms: i64,
    /// How long the entry stays visible,
    ///  in milliseconds.
    duration_ms: i64,
    /// Whether the user is on this message,
    ///  which stops its visible time until it is released.
    held: bool,
}

/// Methods of `FeedbackEntry`.
impl FeedbackEntry {
    /// What:
    ///      `is_expired_at` reports whether the full visible time has elapsed at `now_ms`.
    /// Why:
    ///      Expiry is the single boundary rule the queue applies,
    ///  so tests can pin it exactly.
    ///      A clock value before the show time gives a negative elapsed time,
    ///  which never expires.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isExpiredAt(nowMs: number): boolean { return nowMs - this.shownAtMs >= this.durationMs; }
    /// ```
    fn is_expired_at(
        &self,
        now_ms: i64,
    ) -> bool {
        let elapsed_ms = now_ms.saturating_sub(self.shown_at_ms);
        return elapsed_ms >= self.duration_ms;
    }

    /// What:
    ///      `expires_at_ms` returns the clock value at which this entry's visible time is fully elapsed.
    /// Why:
    ///      The wiring step waits for the earliest of these instead of polling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const expiresAtMs = this.shownAtMs + this.durationMs;
    /// ```
    fn expires_at_ms(&self) -> i64 {
        return self.shown_at_ms.saturating_add(self.duration_ms);
    }

    /// What:
    ///      `expires_at_ms` above is the clock value an entry is due at;
    ///  `next_expiry_ms` asks it only of the entries the user is not on.
    /// Why:
    ///      A held entry has no due time at all,
    ///  so the wiring step waits for nothing while the pill is held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const nextExpiryMs = entries.filter(e => !e.held).map(e => e.shownAtMs + e.durationMs).sort()[0] ?? null;
    /// ```
    fn due_at_ms(&self) -> Option<i64> {
        if self.held {
            return None;
        }
        return Some(self.expires_at_ms());
    }
}

/// What:
///      `pub struct FeedbackQueue` is an immutable set of visible transient messages.
/// Why:
///      The player keeps one value and replaces it on each event,
///  so every state is reproducible.
///      At most one message per kind and at most one message per id is kept at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FeedbackQueue { private constructor(private readonly entries: FeedbackEntry[]) {} }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackQueue {
    /// Queued entries,
    ///  in the order they were added.
    entries: Vec<FeedbackEntry>,
}

/// Methods of `FeedbackQueue`.
impl FeedbackQueue {
    /// What:
    ///      `EMPTY` is a queue with no visible messages.
    /// Why:
    ///      Starting every screen from the same value keeps the initial state identical.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly EMPTY: FeedbackQueue = new FeedbackQueue([]);
    /// ```
    pub const EMPTY: FeedbackQueue = FeedbackQueue {
        entries: Vec::new(),
    };

    /// What:
    ///      `show` returns a queue in which `message` is visible from `now_ms` for its kind's default time.
    /// Why:
    ///      A new message replaces the visible one of the same kind,
    ///  and a repeated id restarts its timer.
    ///      The default time is always in range,
    ///  so this method cannot fail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// show(message, nowMs, durationMs = defaults[message.kind]): FeedbackQueue
    /// ```
    pub fn show(
        &self,
        message: FeedbackMessage,
        now_ms: i64,
    ) -> FeedbackQueue {
        let duration_ms = message.kind().default_duration_ms();
        return self.show_entry(message, now_ms, duration_ms);
    }

    /// What:
    ///      `show_for` is `show` with a caller-chosen visible time.
    /// Why:
    ///      Each entry keeps its own timer,
    ///  so a short-lived message can expire before the default one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// showFor(message, nowMs, durationMs): FeedbackQueue  // throws outside 1 to FEEDBACK_MAX_DURATION_MS
    /// ```
    ///
    /// # Errors
    ///
    /// Returns `FeedbackError::DurationOutOfRange` when `duration_ms` is outside 1 through `FEEDBACK_MAX_DURATION_MS`.
    pub fn show_for(
        &self,
        message: FeedbackMessage,
        now_ms: i64,
        duration_ms: i64,
    ) -> Result<FeedbackQueue, FeedbackError> {
        if !(1..=FEEDBACK_MAX_DURATION_MS).contains(&duration_ms) {
            return Err(FeedbackError::DurationOutOfRange {
                duration_ms,
            });
        }
        return Ok(self.show_entry(message, now_ms, duration_ms));
    }

    /// What:
    ///      `show_entry` appends `message`,
    ///  after dropping every entry it supersedes.
    /// Why:
    ///      Same-kind replacement and id reuse both remove the older entry,
    ///  so the invariant holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const kept = entries.filter(e => e.message.id !== message.id && e.message.kind !== message.kind);
    /// ```
    fn show_entry(
        &self,
        message: FeedbackMessage,
        now_ms: i64,
        duration_ms: i64,
    ) -> FeedbackQueue {
        let mut entries: Vec<FeedbackEntry> = Vec::new();
        for entry in &self.entries {
            if entry.message.id() != message.id()
                && (message.kind() == FeedbackKind::Unasked || entry.message.kind() != message.kind()) {
                entries.push(entry.clone());
            }
        }
        entries.push(FeedbackEntry {
            message,
            shown_at_ms: now_ms,
            duration_ms,
            held: false,
        });
        return FeedbackQueue {
            entries,
        };
    }

    /// What:
    ///      `dismiss` returns a queue without the message with `id`.
    /// Why:
    ///      Dismissal by id cannot remove a newer message that replaced the one the user saw,
    ///      and an unknown id leaves the visible messages unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dismiss(id: string): FeedbackQueue { return new FeedbackQueue(this.entries.filter(e => e.message.id !== id)); }
    /// ```
    pub fn dismiss(
        &self,
        id: &str,
    ) -> FeedbackQueue {
        let mut entries: Vec<FeedbackEntry> = Vec::new();
        for entry in &self.entries {
            if entry.message.id() != id {
                entries.push(entry.clone());
            }
        }
        return FeedbackQueue {
            entries,
        };
    }

    /// What:
    ///      `expire` returns a queue without the entries whose visible time has elapsed at `now_ms`
    ///  and that the user is not on.
    /// Why:
    ///      The caller supplies the clock,
    ///  so the queue never reads time and expiry stays deterministic,
    ///  and a held entry keeps its place however far the clock moves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expire(nowMs: number): FeedbackQueue {
    ///   return new FeedbackQueue(this.entries.filter(e => e.held || !e.isExpiredAt(nowMs)));
    /// }
    /// ```
    pub fn expire(
        &self,
        now_ms: i64,
    ) -> FeedbackQueue {
        let mut entries: Vec<FeedbackEntry> = Vec::new();
        for entry in &self.entries {
            if entry.held || !entry.is_expired_at(now_ms) {
                entries.push(entry.clone());
            }
        }
        return FeedbackQueue {
            entries,
        };
    }

    /// What:
    ///      `hold` returns a queue in which the message with `id` keeps its place however far the clock moves.
    /// Why:
    ///      D8 as amended on 2026-12-04 stops the Undo and notice pill's visible time while keyboard focus is inside it
    ///  or the pointer is over it,
    ///  and an entry carries that stop itself,
    ///  so a message that is dismissed,
    ///  expired or replaced takes the stop with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hold(id: string): FeedbackQueue {
    ///   return new FeedbackQueue(this.entries.map(e => (e.message.id === id ? { ...e, held: true } : e)));
    /// }
    /// ```
    pub fn hold(
        &self,
        id: &str,
    ) -> FeedbackQueue {
        let mut entries: Vec<FeedbackEntry> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let mut kept = entry.clone();
            if kept.message.id() == id {
                kept.held = true;
            }
            entries.push(kept);
        }
        return FeedbackQueue {
            entries,
        };
    }

    /// What:
    ///      `release` returns a queue in which the message with `id` is timed again from `now_ms` and no longer held.
    /// Why:
    ///      The record reads "starts again" as the whole visible time starting over once focus and the pointer have both
    ///  left,
    ///  so a user who leaves near the end still has the whole time to read the pill.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// release(id: string, nowMs: number): FeedbackQueue {
    ///   return new FeedbackQueue(
    ///     this.entries.map(e => (e.message.id === id ? { ...e, shownAtMs: nowMs, held: false } : e)),
    ///   );
    /// }
    /// ```
    pub fn release(
        &self,
        id: &str,
        now_ms: i64,
    ) -> FeedbackQueue {
        let mut entries: Vec<FeedbackEntry> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let mut kept = entry.clone();
            if kept.message.id() == id {
                kept.shown_at_ms = now_ms;
                kept.held = false;
            }
            entries.push(kept);
        }
        return FeedbackQueue {
            entries,
        };
    }

    /// What:
    ///      `visible` returns the messages in top-to-bottom display order:
    ///  Undo above error.
    /// Why:
    ///      The overlay draws the list as given,
    ///  so the display order is decided once here,
    ///      independent of the order the messages were shown in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visible(): FeedbackMessage[] { return sortBy(this.entries, kindRank).map(e => e.message); }
    /// ```
    pub fn visible(&self) -> Vec<FeedbackMessage> {
        let mut ordered: Vec<&FeedbackEntry> = self.entries.iter().collect();
        ordered.sort_by_key(entry_display_rank);
        let mut messages: Vec<FeedbackMessage> = Vec::with_capacity(ordered.len());
        for entry in ordered {
            messages.push(entry.message.clone());
        }
        return messages;
    }

    /// What:
    ///      `next_expiry_ms` returns the earliest clock value at which a visible entry the user is not on expires.
    /// Why:
    ///      A single delay wakes the caller in time for every message,
    ///  and `None` means no timer is needed,
    ///  which is the whole answer while the pill is held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextExpiryMs(): number | null { return min(this.entries.map(e => e.dueAtMs()).filter(x => x !== null)) ?? null; }
    /// ```
    pub fn next_expiry_ms(&self) -> Option<i64> {
        return self.entries.iter().filter_map(FeedbackEntry::due_at_ms).min();
    }
}

/// What:
/// `entry_display_rank` is the display rank of an entry's message kind.
/// Why:
/// the visible order sorts entries by this key,
/// and a sort key is a function of the entry alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryDisplayRank = (entry: FeedbackEntry): number => displayRank(entry.message.kind);
/// ```
fn entry_display_rank(entry: &&FeedbackEntry) -> u8 {
    return display_rank(entry.message.kind());
}

/// What:
///      `display_rank` gives the top-to-bottom position of a kind,
///  where a lower rank is drawn higher.
/// Why:
///      Decision D29 places the Undo message above the error message,
///  and a neutral notice sits between them,
///  whatever order they were shown in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEEDBACK_DISPLAY_ORDER: FeedbackKind[] = ["UNDO", "NOTICE", "ERROR"];
/// ```
fn display_rank(kind: FeedbackKind) -> u8 {
    return match kind {
        FeedbackKind::Undo => 0,
        FeedbackKind::Notice | FeedbackKind::Unasked => 1,
        FeedbackKind::Error => 2,
    };
}

/// Unit tests in `feedback_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
