// What:     `package dev.monochromatic.musicplayer` places the JNI adapter beside the
//           other native bridges of the app.
// Why:      It crosses `NativeBridge` to the shared Rust decider and owns the one native
//           handle that process call uses.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the notice event and decision types this adapter
//           translates to and from the Rust decider's packed integers.
// Why:      The controller owns the app-facing model while this file only encodes the
//           crossing.
//
// In TS you'd write (pseudocode):
// ```ts
// import type {
//   KeystoreAnswerKind,
//   KeystoreNoticeDecision,
//   KeystoreNoticeEvent,
//   KeystoreNoticeDecider,
//   KeystoreScreenRows,
// } from "./core/KeystoreNotices";
// ```
import dev.monochromatic.musicplayer.core.KeystoreAnswerKind
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecider
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.KeystoreNoticeEvent
import dev.monochromatic.musicplayer.core.KeystoreScreenRows

// What:     `private const val EVENT_KEYSTORE_ANSWERED: Int = 0` names the wire code of a
//           keystore-answer event.
// Why:      The Rust export reads the same code from its own constant, and the adapter
//           must spell the protocol value once.
//
// In TS you'd write (pseudocode):
// ```ts
// const EVENT_KEYSTORE_ANSWERED = 0;
// ```
/** Wire code of a platform keystore-answer event. */
private const val EVENT_KEYSTORE_ANSWERED: Int = 0

/** Wire code of a folder-lock-opened event. */
private const val EVENT_LOCK_OPENED: Int = 1

/** Wire code of a folder-opened event. */
private const val EVENT_FOLDER_OPENED: Int = 2

/** Wire code of a launch-folder-reopened event. */
private const val EVENT_LAUNCH_FOLDER_REOPENED: Int = 3

/** Wire code of a last-track-stayed-sealed event. */
private const val EVENT_LAST_TRACK_STAYED_SEALED: Int = 4

/** Wire code of a screen-rows-changed event. */
private const val EVENT_ROWS_CHANGED: Int = 5

/** Wire code of a new-store-generation-started event. */
private const val EVENT_NEW_GENERATION_STARTED: Int = 6

/** Wire code of a secret-opened event. */
private const val EVENT_SECRET_OPENED: Int = 7

/** Wire code of a prompt-dismissed event. */
private const val EVENT_PROMPT_DISMISSED: Int = 8

/** Wire code of a track-picked event. */
private const val EVENT_TRACK_PICKED: Int = 9

/** Wire code of an opened keystore answer. */
private const val ANSWER_OPENED: Int = 0

/** Wire code of a keystore answer that waits for the person. */
private const val ANSWER_NEEDS_YOU: Int = 1

/** Wire code of an unreachable keystore answer. */
private const val ANSWER_UNREACHABLE: Int = 2

/** Wire code of a lost keystore answer. */
private const val ANSWER_LOST: Int = 3

/** Wire code of the waiting screen-row state. */
private const val ROWS_WAITING: Int = 0

/** Wire code of the measuring screen-row state. */
private const val ROWS_MEASURING: Int = 1

/** Wire code of the measured screen-row state. */
private const val ROWS_MEASURED: Int = 2

/** Decision bit of the waiting-for-keyring notice. */
private const val BIT_WAITING_FOR_KEYRING: Int = 1

/** Decision bit of the measuring-again notice. */
private const val BIT_MEASURING_AGAIN: Int = 1 shl 1

/** Decision bit of the last-track-not-reopened line. */
private const val BIT_LAST_TRACK_NOT_REOPENED: Int = 1 shl 2

/** Decision bit of the settings-only no-keystore line. */
private const val BIT_NO_KEYRING: Int = 1 shl 3

/** Decision bit of the one-time system-ask permission. */
private const val BIT_MAY_ASK_UNLOCK: Int = 1 shl 4

// What:     `private fun answerCode(answer)` maps a Kotlin answer variant to its wire code.
// Why:      JNI carries a primitive int for the four-way answer.
//
// In TS you'd write (pseudocode):
// ```ts
// const answerCode = (answer: KeystoreAnswerKind): number =>
//   ({ OPENED: 0, NEEDS_YOU: 1, UNREACHABLE: 2, LOST: 3 })[answer];
// ```
/** Returns the wire code of [answer]. */
private fun answerCode(answer: KeystoreAnswerKind): Int = when (answer) {
    KeystoreAnswerKind.OPENED -> ANSWER_OPENED
    KeystoreAnswerKind.NEEDS_YOU -> ANSWER_NEEDS_YOU
    KeystoreAnswerKind.UNREACHABLE -> ANSWER_UNREACHABLE
    KeystoreAnswerKind.LOST -> ANSWER_LOST
}

// What:     `private fun rowsCode(rows)` maps a screen-row state to its wire code.
// Why:      JNI carries a primitive int for the three-way row state.
//
// In TS you'd write (pseudocode):
// ```ts
// const rowsCode = (rows: KeystoreScreenRows): number => ({ WAITING: 0, MEASURING: 1, MEASURED: 2 })[rows];
// ```
/** Returns the wire code of [rows]. */
private fun rowsCode(rows: KeystoreScreenRows): Int = when (rows) {
    KeystoreScreenRows.WAITING -> ROWS_WAITING
    KeystoreScreenRows.MEASURING -> ROWS_MEASURING
    KeystoreScreenRows.MEASURED -> ROWS_MEASURED
}

/**
 * What:     `private class EncodedEvent(kind, detail)` pairs the two integers one observe
 *           call carries.
 * Why:      The event code and its optional detail stay together for the crossing.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type EncodedEvent = { kind: number; detail: number };
 * ```
 */
private class EncodedEvent(
    /** Wire code of the event. */
    val kind: Int,
    /** Wire code of the event's detail argument, zero when unused. */
    val detail: Int,
)

// What:     `private fun encode(event)` turns one Kotlin event into its two wire integers.
// Why:      Every event's code and detail live in one mapping beside the constants.
//
// In TS you'd write (pseudocode):
// ```ts
// function encode(event: KeystoreNoticeEvent): EncodedEvent { /* map each variant */ }
// ```
/** Encodes one notice event for the Rust export. */
private fun encode(event: KeystoreNoticeEvent): EncodedEvent = when (event) {
    is KeystoreNoticeEvent.KeystoreAnswered -> EncodedEvent(EVENT_KEYSTORE_ANSWERED, answerCode(event.answer))
    KeystoreNoticeEvent.LockOpened -> EncodedEvent(EVENT_LOCK_OPENED, 0)
    KeystoreNoticeEvent.FolderOpened -> EncodedEvent(EVENT_FOLDER_OPENED, 0)
    KeystoreNoticeEvent.LaunchFolderReopened -> EncodedEvent(EVENT_LAUNCH_FOLDER_REOPENED, 0)
    KeystoreNoticeEvent.LastTrackStayedSealed -> EncodedEvent(EVENT_LAST_TRACK_STAYED_SEALED, 0)
    is KeystoreNoticeEvent.RowsChanged -> EncodedEvent(EVENT_ROWS_CHANGED, rowsCode(event.rows))
    is KeystoreNoticeEvent.NewGenerationStarted ->
        EncodedEvent(EVENT_NEW_GENERATION_STARTED, if (event.olderExists) 1 else 0)
    KeystoreNoticeEvent.SecretOpened -> EncodedEvent(EVENT_SECRET_OPENED, 0)
    KeystoreNoticeEvent.PromptDismissed -> EncodedEvent(EVENT_PROMPT_DISMISSED, 0)
    KeystoreNoticeEvent.TrackPicked -> EncodedEvent(EVENT_TRACK_PICKED, 0)
}

// What:     `private fun decode(bits)` turns the packed integer flags into a decision.
// Why:      The UI reads named booleans rather than bit positions.
//
// In TS you'd write (pseudocode):
// ```ts
// const decode = (bits: number): KeystoreNoticeDecision => ({
//   waitingForKeyring: (bits & 1) !== 0, measuringAgain: (bits & 2) !== 0,
//   lastTrackNotReopened: (bits & 4) !== 0, noKeyring: (bits & 8) !== 0, mayAskUnlock: (bits & 16) !== 0,
// });
// ```
/** Decodes the packed decision bits into the app-facing decision. */
private fun decode(bits: Int): KeystoreNoticeDecision = KeystoreNoticeDecision(
    waitingForKeyring = (bits and BIT_WAITING_FOR_KEYRING) != 0,
    measuringAgain = (bits and BIT_MEASURING_AGAIN) != 0,
    lastTrackNotReopened = (bits and BIT_LAST_TRACK_NOT_REOPENED) != 0,
    noKeyring = (bits and BIT_NO_KEYRING) != 0,
    mayAskUnlock = (bits and BIT_MAY_ASK_UNLOCK) != 0,
)

/**
 * What:     `private class NativeKeystoreNoticeDecider` owns the native handle of one
 *           shared Rust decider through `NativeBridge`.
 * Why:      The production controller asks the real shared rule through this adapter.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class NativeKeystoreNoticeDecider implements KeystoreNoticeDecider {
 *   private handle = NativeBridge.nativeKeystoreNoticeCreate();
 *   readonly delayMs = NativeBridge.nativeKeystoreNoticeDelayMs();
 *   observe(event, nowMs) { ... }
 *   decide(nowMs) { ... }
 *   close() { ... }
 * }
 * ```
 */
internal class NativeKeystoreNoticeDecider : KeystoreNoticeDecider {
    /** Opaque Rust decider handle, `0` when creation failed. */
    private var handle: Long = NativeBridge.nativeKeystoreNoticeCreate()

    /** Shared delay in milliseconds read from the Rust constant. */
    override val delayMs: Long = NativeBridge.nativeKeystoreNoticeDelayMs()

    /** Applies [event] at [nowMs] through the native decider and decodes its flags. */
    override fun observe(event: KeystoreNoticeEvent, nowMs: Long): KeystoreNoticeDecision {
        if (handle == 0L) {
            return KeystoreNoticeDecision.HIDDEN
        }
        /** Encoded event kind and detail sent to the native decider. */
        val encoded: EncodedEvent = encode(event)
        /** Packed five-flag decision returned by the native decider. */
        val bits: Int = NativeBridge.nativeKeystoreNoticeObserve(
            handle = handle,
            eventKind = encoded.kind,
            detail = encoded.detail,
            nowMs = nowMs,
        )
        return decode(bits)
    }

    /** Re-evaluates the native decider at [nowMs] and decodes its flags. */
    override fun decide(nowMs: Long): KeystoreNoticeDecision {
        if (handle == 0L) {
            return KeystoreNoticeDecision.HIDDEN
        }
        /** Packed five-flag decision returned by the native decider. */
        val bits: Int = NativeBridge.nativeKeystoreNoticeDecide(handle = handle, nowMs = nowMs)
        return decode(bits)
    }

    /** Releases the native decider handle, if one exists. */
    override fun close() {
        if (handle != 0L) {
            NativeBridge.nativeKeystoreNoticeRelease(handle)
            handle = 0L
        }
    }
}
