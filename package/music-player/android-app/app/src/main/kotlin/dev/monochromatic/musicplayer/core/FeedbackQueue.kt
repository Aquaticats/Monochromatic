// What:     `package dev.monochromatic.musicplayer.core` places the feedback queue beside the other pure logic.
// Why:      The queue holds transient message state with no Compose or Android dependency,
//           so the host JVM can verify it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal const val FEEDBACK_ERROR_DURATION_MS: Long = 4_000L` is the default visible time of an error.
// Why:      The D83 feedback-overlay study (`package/music-player/design/questions/feedback-overlay.template.html`)
//           used Compose's Short snackbar duration, which material3 maps to 4000 ms
//           (`SnackbarDuration.toMillis` in SnackbarHost.kt, unchanged in 1.5.0)
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_ERROR_DURATION_MS = 4000;
// ```
/** Default visible time of one error message in milliseconds, before any platform accessibility adjustment. */
internal const val FEEDBACK_ERROR_DURATION_MS: Long = 4_000L

// What:     `internal const val FEEDBACK_UNDO_DURATION_MS: Long = 4_000L` is the default visible time of Undo.
// Why:      The D83 feedback-overlay study (`package/music-player/design/questions/feedback-overlay.template.html`)
//           showed the Undo message with the same Short duration as the error message.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_UNDO_DURATION_MS = 4000;
// ```
/** Default visible time of one Undo message in milliseconds, before any platform accessibility adjustment. */
internal const val FEEDBACK_UNDO_DURATION_MS: Long = 4_000L

// What:     `internal const val FEEDBACK_NOTICE_DURATION_MS: Long = 4_000L` is the default visible time of a notice.
// Why:     A notice reports progress that the user can watch in the row itself, so it uses the same short time as an
//           error.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_NOTICE_DURATION_MS = 4000;
// ```
/** Default visible time of one notice message in milliseconds, before any platform accessibility adjustment. */
internal const val FEEDBACK_NOTICE_DURATION_MS: Long = 4_000L

// What:     `internal val FEEDBACK_DISPLAY_ORDER: List<FeedbackKind>` lists kinds from top to bottom.
// Why:      D29 places the Undo message above the error message, whatever order they were shown in. The notice
//           kind (File details, re-analysis progress) sits between them: the actionable Undo leads, and a status
//           line never covers an error. Every declared kind is listed once, so none gets an accidental position.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_DISPLAY_ORDER: FeedbackKind[] =
//   ["UNDO", "NOTICE", "KEYSTORE_NOTICE", "KEYSTORE_LINE", "ERROR"];
// ```
/** Top-to-bottom display order of feedback kinds; it holds every kind of [FeedbackKind] exactly once. */
internal val FEEDBACK_DISPLAY_ORDER: List<FeedbackKind> = listOf(
    FeedbackKind.UNDO,
    FeedbackKind.NOTICE,
    FeedbackKind.KEYSTORE_NOTICE,
    FeedbackKind.KEYSTORE_LINE,
    FeedbackKind.ERROR,
)

// What:     `enum class FeedbackKind` declares the five closed kinds of transient feedback.
// Why:      Replacement, ordering and default duration depend only on which kind a message is.
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackKind = "ERROR" | "UNDO" | "NOTICE" | "KEYSTORE_NOTICE" | "KEYSTORE_LINE";
// ```
/** Kinds of transient feedback shown above the player content. */
enum class FeedbackKind(
    // What:     `val defaultDurationMs: Long` stores the visible time used when a show call names none.
    // Why:      Each kind keeps its own accepted duration next to the kind itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // defaultDurationMs: number;
    // ```
    /** Visible time in milliseconds used when a show call does not supply its own duration. */
    val defaultDurationMs: Long,
    // What:     `val isPill: Boolean` says whether this kind is drawn as the Undo and notice pill.
    // Why:      D8 as amended on 2026-12-04 pauses and lengthens the pill alone, and D83 keeps the error message on its
    //           own timing, so one flag says which kinds the pause and the platform timeout reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isPill: boolean;
    // ```
    /** Whether this kind is the Undo and notice pill, whose visible time stops while the user is on it. */
    val isPill: Boolean,
) {
    // What:     `ERROR` names a failed operation whose outcome text is the message.
    // Why:      Error messages are replaced by the next error and never offer Undo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ERROR = "ERROR";
    // ```
    /** A failed operation whose text states the outcome. */
    ERROR(FEEDBACK_ERROR_DURATION_MS, isPill = false),

    // What:     `UNDO` names a successful reversible operation with an Undo action.
    // Why:      The Undo message is a separate capability from the error message and can be visible with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // UNDO = "UNDO";
    // ```
    /** A successful reversible operation that offers an Undo action. */
    UNDO(FEEDBACK_UNDO_DURATION_MS, isPill = true),

    // What:     `NOTICE` names an operation in progress or a neutral status, with no action.
    // Why:     A progress line such as re-analysing a track is neither an error nor an Undo, and must not replace
    //           either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NOTICE = "NOTICE";
    // ```
    /** A neutral status message about an operation in progress, which offers no action. */
    NOTICE(FEEDBACK_NOTICE_DURATION_MS, isPill = true),

    /** A keystore status notice whose own slot keeps it beside other notices. */
    KEYSTORE_NOTICE(FEEDBACK_NOTICE_DURATION_MS, isPill = true),

    /** A keystore line whose own slot keeps it beside a keystore status notice. */
    KEYSTORE_LINE(FEEDBACK_NOTICE_DURATION_MS, isPill = true),
}

// What:     `enum class FeedbackGlyph` names the optional leading symbol of a message.
// Why:      A warning message shows a shape beside its text, so its state never rests on
//           color alone.
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackGlyph = "NONE" | "WARNING";
// ```
/** Optional leading symbol drawn before a feedback message's text. */
enum class FeedbackGlyph {
    /** No leading symbol; the kind's own styling and text carry the message. */
    NONE,
    /** The warning triangle, used when a notice warns about a degraded state. */
    WARNING,
}

// What:     `data class FeedbackMessage` holds one message's stable id, text, kind, optional action label and glyph.
// Why:      The overlay and the queue both read the same immutable value, and invalid text is rejected at construction.
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackMessage = {
//   id: string; text: string; kind: FeedbackKind; actionLabel: string | null; glyph: FeedbackGlyph;
// };
// ```
/** One transient message, identified by a caller-owned id that dismissal and actions use. */
data class FeedbackMessage(
    // What:     `val id: String` is the caller's stable key for this message.
    // Why:      Dismissal and action callbacks name the message by this key, never by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // id: string;
    // ```
    /** Stable key used to dismiss the message and to report its action. */
    val id: String,
    // What:     `val text: String` is the literal message shown to the user.
    // Why:      The overlay limits the visible lines; the text itself is never shortened by the model.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text: string;
    // ```
    /** Message text shown to the user; never blank. */
    val text: String,
    // What:     `val kind: FeedbackKind` selects replacement, ordering and default duration.
    // Why:      The kind is the only property that decides which messages can be visible together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kind: FeedbackKind;
    // ```
    /** Kind that selects replacement, display order and default visible time. */
    val kind: FeedbackKind,
    // What:     `val actionLabel: String?` is the optional action button text, or null when none is offered.
    // Why:      Undo carries its action here, and any kind may carry one, so the overlay needs only one field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actionLabel: string | null;
    // ```
    /** Label of the action button, or null when the message offers no action; never blank when present. */
    val actionLabel: String?,
    /** Optional leading symbol shown before the text, or [FeedbackGlyph.NONE] when none is drawn. */
    val glyph: FeedbackGlyph = FeedbackGlyph.NONE,
) {
    // What:     `init` checks each field once when the message is constructed.
    // Why:      A blank id cannot be dismissed reliably and a blank text would show an empty message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id.trim() === "") throw new Error("Feedback message id must not be blank.");
    // ```
    init {
        require(id.isNotBlank()) { "Feedback message id must not be blank." }
        require(text.isNotBlank()) { "Feedback message text must not be blank." }
        require(actionLabel == null || actionLabel.isNotBlank()) {
            "Feedback action label must not be blank when present."
        }
    }
}

// What:     `private data class FeedbackEntry` pairs one message with the clock value and duration it was shown with.
// Why:      Expiry needs the show time and duration, which the public message does not carry.
//
// In TS you'd write (pseudocode):
// ```ts
// type FeedbackEntry = { message: FeedbackMessage; shownAtMs: number; durationMs: number };
// ```
/** One visible message together with the clock value at which it appeared and how long it stays. */
private data class FeedbackEntry(
    // What:     `val message: FeedbackMessage` is the message presented while the entry is visible.
    // Why:      The queue returns messages to the overlay and keeps timing beside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // message: FeedbackMessage;
    // ```
    /** Message presented while this entry is visible. */
    val message: FeedbackMessage,
    // What:     `val shownAtMs: Long` is the caller's clock value when the entry was shown.
    // Why:      Elapsed time is computed from this value and the clock value the caller passes to expiry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shownAtMs: number;
    // ```
    /** Caller clock value in milliseconds at which this entry was shown. */
    val shownAtMs: Long,
    // What:     `val durationMs: Long` is how long the entry stays visible.
    // Why:      The wiring step can pass a platform-adjusted duration per show call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durationMs: number;
    // ```
    /** Visible time of this entry in milliseconds. */
    val durationMs: Long,
    // What:     `val held: Boolean` says whether this entry's visible time is stopped because the user is on it.
    // Why:      D8 as amended on 2026-12-04 stops the pill's time while keyboard focus is inside it or the pointer is
    //           over it, so the entry itself remembers the stop and no timer can expire it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held: boolean;
    // ```
    /** Whether the user is on this message, which stops its visible time until it is released. */
    val held: Boolean,
) {
    // What:     `fun isExpiredAt(nowMs: Long): Boolean` reports whether the full visible time has elapsed.
    // Why:      Expiry is the single boundary rule the queue applies, so tests can pin it exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isExpiredAt(nowMs: number): boolean { return nowMs - this.shownAtMs >= this.durationMs; }
    // ```
    /** Reports true once the elapsed time since the entry was shown reaches its duration. */
    fun isExpiredAt(nowMs: Long): Boolean {
        // What:     `val elapsedMs: Long` is the time since the entry was shown.
        // Why:      A clock value before the show time gives a negative elapsed time, which never expires.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const elapsedMs = nowMs - this.shownAtMs;
        // ```
        /** Milliseconds between the show time and the supplied clock value, negative if the clock is earlier. */
        val elapsedMs: Long = nowMs - shownAtMs
        return elapsedMs >= durationMs
    }

    // What:     `fun expiryMs(): Long` gives the clock value at which the whole visible time has elapsed.
    // Why:      The wiring step waits for the earliest of these, and a visible time the platform calls indefinite
    //           (Long.MAX_VALUE) would overflow into a negative clock value, so the sum saturates at the largest value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expiryMs(): number { return Math.min(Number.MAX_SAFE_INTEGER, this.shownAtMs + this.durationMs); }
    // ```
    /** Clock value in milliseconds at which this entry's visible time has fully elapsed, saturating at the largest. */
    fun expiryMs(): Long =
        if (durationMs > Long.MAX_VALUE - shownAtMs) Long.MAX_VALUE else shownAtMs + durationMs
}

// What:     `class FeedbackQueue` is an immutable set of visible messages with pure transition functions.
// Why:      The player keeps one value and replaces it on each event, so every state is reproducible and testable.
//
// In TS you'd write (pseudocode):
// ```ts
// class FeedbackQueue { private constructor(private readonly entries: FeedbackEntry[]) {} }
// ```
/**
 * Immutable set of visible transient messages; every transition returns a new queue.
 * At most one message per kind and at most one message per id is kept at any time.
 */
class FeedbackQueue private constructor(
    // What:     `private val entries: List<FeedbackEntry>` holds the visible entries.
    // Why:      A read-only list cannot be mutated by a caller that holds an older queue value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly entries: readonly FeedbackEntry[];
    // ```
    /** Visible entries in the order they were last shown. */
    private val entries: List<FeedbackEntry>,
) {
    // What:     `fun show(...)` returns a queue where the message is the only one of its kind and its id.
    // Why:      A new message replaces the visible one of the same kind, and a repeated id restarts its timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // show(message, nowMs, durationMs = defaults[message.kind]): FeedbackQueue
    // ```
    /**
     * Returns a queue in which [message] replaces any entry of its kind or with its id and is visible from [nowMs].
     * Throws [IllegalArgumentException] when [durationMs] is not at least one millisecond.
     */
    fun show(
        message: FeedbackMessage,
        nowMs: Long,
        durationMs: Long = message.kind.defaultDurationMs,
    ): FeedbackQueue {
        // What:     `require(durationMs >= 1L)` refuses a visible time that would expire the message at once.
        // Why:      The longest visible time is not this queue's to type: the platform's accessibility timeout owns it
        //           (D8 as amended on 2026-12-04), and Android's setting offers two minutes, so only the floor stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (durationMs < 1) throw new Error(`Feedback duration must be at least 1 ms, was ${durationMs}.`);
        // ```
        require(durationMs >= 1L) { "Feedback duration must be at least 1 ms, was $durationMs." }
        // What:     `val kept: List<FeedbackEntry>` drops every entry the new message supersedes.
        // Why:      Same-kind replacement and id reuse both remove the older entry, so the invariant holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = entries.filter(e => e.message.id !== message.id && e.message.kind !== message.kind);
        // ```
        /** Entries that the new message does not supersede, in their existing order. */
        val kept: List<FeedbackEntry> = entries.filterNot { entry ->
            entry.message.id == message.id || entry.message.kind == message.kind
        }
        // What:     `FeedbackEntry(..., held = false)` records the new message as not being on screen for the user yet.
        // Why:      A message that replaces the pill the user is on starts its own untouched visible time, and the
        //           surface still under the user reports the pointer or the focus again whenever the message it draws
        //           changes (`feedbackMessageSurface` in `FeedbackOverlay.kt`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new FeedbackQueue([...kept, { message, shownAtMs: nowMs, durationMs, held: false }]);
        // ```
        return FeedbackQueue(
            kept + FeedbackEntry(message = message, shownAtMs = nowMs, durationMs = durationMs, held = false),
        )
    }

    // What:     `fun dismiss(id: String)` removes the entry with that id and leaves every other entry as it is.
    // Why:      Dismissal by id cannot remove a newer message that replaced the one the user saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dismiss(id: string): FeedbackQueue { return new FeedbackQueue(this.entries.filter(e => e.message.id !== id)); }
    // ```
    /** Returns a queue without the message with [id]; an unknown id leaves the visible messages unchanged. */
    fun dismiss(id: String): FeedbackQueue = FeedbackQueue(entries.filterNot { entry -> entry.message.id == id })

    // What:     `fun hold(id: String)` stops the visible time of the message with that id.
    // Why:      D8 as amended on 2026-12-04 stops the Undo and notice pill's time while keyboard focus is inside it or
    //           the pointer is over it, and a held entry asks for no wake-up and never expires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hold(id: string): FeedbackQueue {
    //   return new FeedbackQueue(this.entries.map(e => (e.message.id === id ? { ...e, held: true } : e)));
    // }
    // ```
    /** Returns a queue in which the message with [id] keeps its place however far the clock moves. */
    fun hold(id: String): FeedbackQueue = FeedbackQueue(
        entries.map { entry -> if (entry.message.id == id) entry.copy(held = true) else entry },
    )

    // What:     `fun release(id: String, nowMs: Long)` starts the message's whole visible time over from [nowMs].
    // Why:      The record reads "starts again" as the whole visible time starting over once focus and the pointer have
    //           both left, so a user who leaves near the end still has the whole time to read the pill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(id: string, nowMs: number): FeedbackQueue {
    //   return new FeedbackQueue(
    //     this.entries.map(e => (e.message.id === id ? { ...e, shownAtMs: nowMs, held: false } : e)),
    //   );
    // }
    // ```
    /** Returns a queue in which the message with [id] is timed again from [nowMs] and no longer held. */
    fun release(
        id: String,
        nowMs: Long,
    ): FeedbackQueue = FeedbackQueue(
        entries.map { entry ->
            if (entry.message.id == id) entry.copy(shownAtMs = nowMs, held = false) else entry
        },
    )

    // What:     `fun expire(nowMs: Long)` removes every entry whose visible time has fully elapsed and that the user is
    //           not on.
    // Why:      The caller supplies the clock, so the queue never reads time and expiry stays deterministic, and a held
    //           entry keeps its place however far the clock moves (D8 as amended on 2026-12-04).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expire(nowMs: number): FeedbackQueue {
    //   return new FeedbackQueue(this.entries.filter(e => e.held || !e.isExpiredAt(nowMs)));
    // }
    // ```
    /** Returns a queue without the entries that are neither held nor past their visible time at [nowMs]. */
    fun expire(nowMs: Long): FeedbackQueue = FeedbackQueue(
        entries.filterNot { entry -> !entry.held && entry.isExpiredAt(nowMs) },
    )

    // What:     `fun visible(): List<FeedbackMessage>` returns the messages in top-to-bottom display order.
    // Why:      The overlay draws the list as given, so the display order is decided once here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // visible(): FeedbackMessage[] { return sortBy(this.entries, kindRank).map(e => e.message); }
    // ```
    /** Returns the visible messages in [FEEDBACK_DISPLAY_ORDER], independent of the order they were shown in. */
    fun visible(): List<FeedbackMessage> =
        entries.sortedBy { entry -> FEEDBACK_DISPLAY_ORDER.indexOf(entry.message.kind) }.map { entry -> entry.message }

    // What:     `fun nextExpiryMs(): Long?` returns the earliest clock value at which an entry that the user is not on
    //           expires.
    // Why:      The wiring step can wait for one delay instead of polling, and null means nothing needs a timer,
    //           which is the whole answer while the pill is held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // nextExpiryMs(): number | null { return min(this.entries.filter(e => !e.held).map(e => e.expiryMs())) ?? null; }
    // ```
    /** Returns the earliest expiry of the entries that are not held, or null when every message is held or none is. */
    fun nextExpiryMs(): Long? = entries.filterNot { entry -> entry.held }.minOfOrNull { entry -> entry.expiryMs() }

    // What:     `companion object` holds the empty queue value.
    // Why:      Callers start from one shared empty value rather than constructing their own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static readonly EMPTY = new FeedbackQueue([]);
    // ```
    /** Holds the shared empty queue. */
    companion object {
        // What:     `val EMPTY: FeedbackQueue` is a queue with no visible messages.
        // Why:      Starting every screen from the same value keeps the initial state identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static readonly EMPTY: FeedbackQueue = new FeedbackQueue([]);
        // ```
        /** Queue with no visible messages. */
        val EMPTY: FeedbackQueue = FeedbackQueue(emptyList())
    }
}
