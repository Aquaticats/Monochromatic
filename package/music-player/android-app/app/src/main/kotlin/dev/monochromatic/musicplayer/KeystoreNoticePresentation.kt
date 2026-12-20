// What:     `package dev.monochromatic.musicplayer` places the notice wording and feedback
//           synchronization beside the feedback host they drive.
// Why:      The player host calls one function to show or clear the keystore notices in
//           the existing feedback overlay.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the decision flags, the feedback message model,
//           its kind and glyph, and the three wording constants.
// Why:      The synchronization builds the same messages the overlay draws and the tests
//           read, without a second copy of their text.
//
// In TS you'd write (pseudocode):
// ```ts
// import {
//   FeedbackGlyph, FeedbackKind, FeedbackMessage, KeystoreNoticeDecision,
//   KEYSTORE_NOTICE_LAST_TRACK_TEXT, KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT,
// } from "./core/...";
// ```
import dev.monochromatic.musicplayer.core.FeedbackGlyph
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_LAST_TRACK_TEXT
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision

// What:     `internal const val KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID: String` identifies
//           the measuring-again pill in the feedback queue.
// Why:      Re-showing or clearing it names one stable id, so a repeated decision replaces
//           its own message instead of stacking another.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID = "keystore-measuring-again";
// ```
/** Feedback queue id of the measuring-again notice. */
internal const val KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID: String = "keystore-measuring-again"

// What:     `internal const val KEYSTORE_LAST_TRACK_FEEDBACK_ID: String` identifies the
//           last-track line in the feedback queue.
// Why:      Re-showing or clearing it names one stable id, so the line stays one message.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEYSTORE_LAST_TRACK_FEEDBACK_ID = "keystore-last-track";
// ```
/** Feedback queue id of the last-track-could-not-be-reopened line. */
internal const val KEYSTORE_LAST_TRACK_FEEDBACK_ID: String = "keystore-last-track"

// What:     `internal fun keystoreFeedbackMessages(decision)` builds the player-screen
//           notices that the decision currently shows.
// Why:      Both the player host sync and its tests ask this one function which messages
//           belong in the feedback overlay.
//
// In TS you'd write (pseudocode):
// ```ts
// function keystoreFeedbackMessages(decision: KeystoreNoticeDecision): FeedbackMessage[] {
//   const messages = [];
//   if (decision.measuringAgain) messages.push({ id: ..., text: ..., kind: "NOTICE", glyph: WARNING });
//   if (decision.lastTrackNotReopened) messages.push({ ... });
//   return messages;
// }
// ```
/** Returns the player-screen feedback messages for [decision], in no forced order. */
internal fun keystoreFeedbackMessages(decision: KeystoreNoticeDecision): List<FeedbackMessage> {
    /** Messages the decision asks the player screen to show. */
    val messages: MutableList<FeedbackMessage> = mutableListOf()
    if (decision.measuringAgain) {
        messages += FeedbackMessage(
            id = KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID,
            text = KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT,
            kind = FeedbackKind.KEYSTORE_NOTICE,
            actionLabel = null,
            glyph = FeedbackGlyph.WARNING,
        )
    }
    if (decision.lastTrackNotReopened) {
        messages += FeedbackMessage(
            id = KEYSTORE_LAST_TRACK_FEEDBACK_ID,
            text = KEYSTORE_NOTICE_LAST_TRACK_TEXT,
            kind = FeedbackKind.KEYSTORE_LINE,
            actionLabel = null,
            glyph = FeedbackGlyph.WARNING,
        )
    }
    return messages
}

// What:     `internal fun syncKeystoreFeedback(decision, feedback)` shows the messages the
//           decision wants and clears the keystore ones it no longer wants.
// Why:      The player host calls it when the decision changes, and clearing names both
//           ids even when a notice never appeared.
//
// In TS you'd write (pseudocode):
// ```ts
// function syncKeystoreFeedback(decision, feedback) {
//   const wanted = keystoreFeedbackMessages(decision);
//   wanted.forEach((m) => feedback.showFeedbackUntilCleared(m));
//   const ids = new Set(wanted.map((m) => m.id));
//   [KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID, KEYSTORE_LAST_TRACK_FEEDBACK_ID]
//     .filter((id) => !ids.has(id)).forEach((id) => feedback.dismiss(id));
// }
// ```
/** Synchronizes the player's feedback overlay with the keystore [decision]. */
internal fun syncKeystoreFeedback(decision: KeystoreNoticeDecision, feedback: FeedbackHostState) {
    /** Messages this decision wants visible now. */
    val wanted: List<FeedbackMessage> = keystoreFeedbackMessages(decision)
    for (message in wanted) {
        feedback.showFeedbackUntilCleared(message)
    }
    /** Ids this decision keeps visible. */
    val wantedIds: Set<String> = wanted.map { message -> message.id }.toSet()
    if (KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID !in wantedIds) {
        feedback.dismiss(KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID)
    }
    if (KEYSTORE_LAST_TRACK_FEEDBACK_ID !in wantedIds) {
        feedback.dismiss(KEYSTORE_LAST_TRACK_FEEDBACK_ID)
    }
}
