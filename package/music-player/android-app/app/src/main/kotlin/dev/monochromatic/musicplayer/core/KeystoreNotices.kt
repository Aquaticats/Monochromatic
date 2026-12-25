// What:     `package dev.monochromatic.musicplayer.core` places the pure keystore-notice
//           types beside the other platform-independent rules.
// Why:      The notice controller only forwards facts to the shared Rust decider, so host
//           tests can move its clock without an Android device or Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `enum class KeystoreAnswerKind` names the four normalized keystore answers.
// Why:      The app maps each platform answer to one variant before forwarding it to the
//           shared notice decider.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeystoreAnswerKind = "OPENED" | "NEEDS_YOU" | "UNREACHABLE" | "LOST";
// ```
/** The four normalized keystore answers the shared notice decider reads. */
enum class KeystoreAnswerKind {
    /** A keystore opened the library secret. */
    OPENED,
    /** A locked keyring waits for the person to unlock it. */
    NEEDS_YOU,
    /** No keystore program or daemon answered. */
    UNREACHABLE,
    /** The keystore item is missing, foreign, or no longer decrypts. */
    LOST,
}

// What:     `enum class KeystoreScreenRows` names the three states of the rows on screen.
// Why:      The shared decider times the waiting and measuring notices from these rows.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeystoreScreenRows = "WAITING" | "MEASURING" | "MEASURED";
// ```
/** State of the rows currently shown by the player. */
enum class KeystoreScreenRows {
    /** Rows wait for true peaks because the sealed store is not open. */
    WAITING,
    /** Rows are still being measured. */
    MEASURING,
    /** No row on screen waits or is being measured. */
    MEASURED,
}

// What:     `sealed interface KeystoreNoticeEvent` lists every fact the app reports to the
//           shared notice decider.
// Why:      One closed hierarchy mirrors `truepeak_core::KeystoreNoticeEvent` without
//           carrying any rule into Kotlin.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeystoreNoticeEvent =
//   | { kind: "KeystoreAnswered"; answer: KeystoreAnswerKind }
//   | { kind: "LockOpened" }
//   | { kind: "FolderOpened" }
//   | { kind: "LaunchFolderReopened" }
//   | { kind: "LastTrackStayedSealed" }
//   | { kind: "RowsChanged"; rows: KeystoreScreenRows }
//   | { kind: "NewGenerationStarted"; olderExists: boolean }
//   | { kind: "SecretOpened" }
//   | { kind: "PromptDismissed" }
//   | { kind: "TrackPicked" };
// ```
/** One fact the app reports to the shared broken-keystore notice decider. */
sealed interface KeystoreNoticeEvent {
    /** The platform keystore gave one normalized answer. */
    data class KeystoreAnswered(
        /** Answer the keystore gave for this open or retry. */
        val answer: KeystoreAnswerKind,
    ) : KeystoreNoticeEvent

    /** A folder's time or Opus lock opened the library secret. */
    data object LockOpened : KeystoreNoticeEvent

    /** A folder opened, or another folder replaced the one on screen. */
    data object FolderOpened : KeystoreNoticeEvent

    /** The launch reopened the saved folder, which also opens a folder. */
    data object LaunchFolderReopened : KeystoreNoticeEvent

    /** The launch's reopened folder is listed and the last track, whose name is kept sealed, did not come back. */
    data object LastTrackStayedSealed : KeystoreNoticeEvent

    /** The rows on the current screen changed state. */
    data class RowsChanged(
        /** New state of the rows on screen. */
        val rows: KeystoreScreenRows,
    ) : KeystoreNoticeEvent

    /** A new store generation started beside an older one. */
    data class NewGenerationStarted(
        /** Whether an older generation is retained beside the new one. */
        val olderExists: Boolean,
    ) : KeystoreNoticeEvent

    /** The library secret opened by a route other than a lock or keystore answer. */
    data object SecretOpened : KeystoreNoticeEvent

    /** The person dismissed the system keystore prompt. */
    data object PromptDismissed : KeystoreNoticeEvent

    /** The person picked a track on screen. */
    data object TrackPicked : KeystoreNoticeEvent
}

// What:     `data class KeystoreNoticeDecision` carries the five flags the shared decider
//           returns.
// Why:      One immutable value lets the screen read each named notice without decoding
//           positional booleans.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeystoreNoticeDecision = {
//   waitingForKeyring: boolean;
//   measuringAgain: boolean;
//   lastTrackNotReopened: boolean;
//   noKeyring: boolean;
//   mayAskUnlock: boolean;
// };
// ```
/** Flags of the notices the shared decider says show and whether the player may ask the system. */
data class KeystoreNoticeDecision(
    /** The waiting-for-keyring notice shows. */
    val waitingForKeyring: Boolean = false,
    /** The measuring-again notice shows. */
    val measuringAgain: Boolean = false,
    /** The last-track-not-reopened line shows. */
    val lastTrackNotReopened: Boolean = false,
    /** The settings-only no-keystore line shows. */
    val noKeyring: Boolean = false,
    /** The player may trigger the system's unlock prompt once. */
    val mayAskUnlock: Boolean = false,
) {
    /** Holds the all-clear decision a fresh launch starts from. */
    companion object {
        /** Decision with every notice hidden and no ask permission. */
        val HIDDEN: KeystoreNoticeDecision = KeystoreNoticeDecision()
    }
}

// What:     `interface KeystoreNoticeDecider` is the thin seam over the shared Rust decider.
// Why:      The production implementation crosses JNI, while the rule itself stays in Rust
//           and the controller only owns the app's clock and current decision.
//
// In TS you'd write (pseudocode):
// ```ts
// interface KeystoreNoticeDecider {
//   readonly delayMs: number;
//   observe(event: KeystoreNoticeEvent, nowMs: bigint): KeystoreNoticeDecision;
//   decide(nowMs: bigint): KeystoreNoticeDecision;
//   close(): void;
// }
// ```
/** Front end to the shared Rust notice decider. */
interface KeystoreNoticeDecider {
    /** Shared delay in milliseconds before a timed notice may show. */
    val delayMs: Long

    /** Applies [event] at [nowMs] and returns the resulting decision. */
    fun observe(event: KeystoreNoticeEvent, nowMs: Long): KeystoreNoticeDecision

    /** Re-evaluates the decision at [nowMs] with no new event. */
    fun decide(nowMs: Long): KeystoreNoticeDecision

    /** Releases the native decider handle. */
    fun close()
}

// What:     `class KeystoreNoticeController` owns one launch's current decision and the
//           monotonic clock the app passes to the Rust decider.
// Why:      It contains no notice rule of its own; every decision comes from the decider
//           while tests move the supplied clock.
//
// In TS you'd write (pseudocode):
// ```ts
// class KeystoreNoticeController {
//   constructor(decider: KeystoreNoticeDecider, clockMs: () => bigint);
//   observe(event: KeystoreNoticeEvent): KeystoreNoticeDecision;
//   decide(): KeystoreNoticeDecision;
// }
// ```
/**
 * Keeps the latest decision from the shared Rust decider.
 *
 * The controller must be called by one owner at a time; it adds no lock around the decider.
 *
 * @param decider shared Rust decider adapter owned by this controller
 * @param clockMs monotonic clock in milliseconds, injected so tests move time themselves
 */
class KeystoreNoticeController(
    private val decider: KeystoreNoticeDecider,
    private val clockMs: () -> Long,
) {
    /** Latest decision returned by the shared decider, or all-clear before the first call. */
    var decision: KeystoreNoticeDecision = KeystoreNoticeDecision.HIDDEN
        private set

    /** Shared delay in milliseconds before a timed notice may show. */
    val delayMs: Long get() = decider.delayMs

    /** Whether any folder was listed yet, which tells a first folder from another one. */
    private var anyFolderListed: Boolean = false

    /** Folder listed last, `null` for the library with no chosen folder. */
    private var folderListed: String? = null

    /** State of the rows last reported. */
    private var rowsReported: KeystoreScreenRows = KeystoreScreenRows.MEASURED

    /**
     * Takes note of the folder now listed and, when it is another one than before, drops what was timed or said for
     * the one before: the measuring-again notice and the last-track line.
     *
     * @param folder folder now listed, `null` for the library with no chosen folder
     */
    fun folderListed(folder: String?): KeystoreNoticeDecision {
        /** Whether this folder takes the place of another one. */
        val another: Boolean = anyFolderListed && folder != folderListed
        anyFolderListed = true
        folderListed = folder
        if (!another) {
            return decision
        }
        /** Rows last reported, told again so the decider is not left holding the ones reported in between. */
        val rows: KeystoreScreenRows = rowsReported
        // Measured rows are what end a measuring-again notice and its timing.
        observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURED))
        // A picked track is what takes the last-track line down; choosing another folder does the same.
        observe(KeystoreNoticeEvent.TrackPicked)
        return observe(KeystoreNoticeEvent.RowsChanged(rows = rows))
    }

    /** Applies [event] at the current clock value and stores the new decision. */
    fun observe(event: KeystoreNoticeEvent): KeystoreNoticeDecision {
        if (event is KeystoreNoticeEvent.RowsChanged) {
            rowsReported = event.rows
        }
        /** Decision the shared decider returned for this event. */
        val next: KeystoreNoticeDecision = decider.observe(event, clockMs())
        decision = next
        return next
    }

    /** Re-evaluates the decider at the current clock value and stores the new decision. */
    fun decide(): KeystoreNoticeDecision {
        /** Decision the shared decider returned for this clock reading. */
        val next: KeystoreNoticeDecision = decider.decide(clockMs())
        decision = next
        return next
    }

    /** Releases the decider handle owned by this controller. */
    fun close() {
        decider.close()
    }
}

// What:     `fun screenRowsOf(measures)` maps the visible rows' measures to the decider's
//           row state.
// Why:      Android never returns `NeedsYou`, so rows are either still missing a peak
//           (`MEASURING`) or complete (`MEASURED`); `WAITING` is never produced here.
//
// In TS you'd write (pseudocode):
// ```ts
// function screenRowsOf(measures: (TrackMeasure | null)[]): KeystoreScreenRows {
//   return measures.length === 0 || measures.every((m) => m?.peakDbtp != null) ? "MEASURED" : "MEASURING";
// }
// ```
/** Returns the screen-row state for the visible rows' measures. */
fun screenRowsOf(measures: List<TrackMeasure?>): KeystoreScreenRows {
    if (measures.isEmpty()) {
        return KeystoreScreenRows.MEASURED
    }
    if (measures.all { measure -> measure?.peakDbtp != null }) {
        return KeystoreScreenRows.MEASURED
    }
    return KeystoreScreenRows.MEASURING
}

// What:     `const val KEYSTORE_NOTICE_LAST_TRACK_TEXT` is the wording of the last-track
//           line.
// Why:      The design's line is shown unchanged on Android.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_NOTICE_LAST_TRACK_TEXT = "The last track couldn't be reopened";
// ```
/** Wording of the line shown when the last track could not be reopened. */
const val KEYSTORE_NOTICE_LAST_TRACK_TEXT: String = "The last track couldn't be reopened"

// What:     `const val KEYSTORE_NOTICE_NO_KEYSTORE_TEXT` is the wording of the settings-only
//           no-keystore line with Android's word "keystore".
// Why:      The design's wording names a keyring, which Android calls a keystore; one
//           constant keeps the Settings line and its tests reading the same text.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_NOTICE_NO_KEYSTORE_TEXT =
//   "No keystore, so the cache is protected only by your music files' sizes and times";
// ```
/** Wording of the settings-only line shown when no keystore answered this launch. */
const val KEYSTORE_NOTICE_NO_KEYSTORE_TEXT: String =
    "No keystore, so the cache is protected only by your music files' sizes and times"
