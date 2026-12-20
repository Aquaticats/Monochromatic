// What:     `package dev.monochromatic.musicplayer` places these host tests beside the JNI
//           decider adapter they drive.
// Why:      The tests load the host native library the unit-test task builds, so they
//           exercise the real shared Rust notice decider with a clock they move themselves.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the notice model, controller, and feedback kind.
// Why:      The tests drive the controller and inspect the feedback messages it produces.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeystoreAnswerKind, KeystoreNoticeController, ... } from "./core/KeystoreNotices";
// ```
import dev.monochromatic.musicplayer.core.FeedbackGlyph
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.KeystoreAnswerKind
import dev.monochromatic.musicplayer.core.KeystoreNoticeController
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.KeystoreNoticeEvent
import dev.monochromatic.musicplayer.core.KeystoreScreenRows
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_LAST_TRACK_TEXT
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.screenRowsOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private fun <T> withController(block)` creates one controller over the real
//           native decider, runs [block] with it, and always releases the handle.
// Why:      Every case needs a fresh launch state and must free the boxed Rust decider.
//
// In TS you'd write (pseudocode):
// ```ts
// function withController(fn: (controller, clock) => void) { ... }
// ```
private fun withController(block: (controller: KeystoreNoticeController, setNow: (Long) -> Unit) -> Unit) {
    /** Clock value the controller reads at each observation or decision. */
    var nowMs: Long = 1_000L
    /** Controller over the host native decider and the test clock. */
    val controller = KeystoreNoticeController(
        decider = NativeKeystoreNoticeDecider(),
        clockMs = { nowMs },
    )
    try {
        block(controller) { next -> nowMs = next }
    } finally {
        controller.close()
    }
}

// What:     `class KeystoreNoticeControllerTest` drives every Android-reachable notice
//           through the real decider and moves its clock by hand.
// Why:      The notices must appear at their exact delays and go on their stated events
//           without any Android device or real sleeping.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("keystore notices", () => { /* cases */ });
// ```
/** Verifies the Android-reachable keystore notices through the real Rust decider with a moved clock. */
class KeystoreNoticeControllerTest {
    /** The measuring-again notice appears at the shared delay and goes when rows are measured. */
    @Test
    fun measuringAgainShowsAtDelayAndGoesWhenRowsAreMeasured() {
        withController { controller, setNow ->
            controller.observe(KeystoreNoticeEvent.NewGenerationStarted(olderExists = true))
            controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURING))
            assertTrue("the shared delay is positive", controller.delayMs > 0L)
            setNow(1_000L + controller.delayMs - 1L)
            assertFalse(controller.decide().measuringAgain)
            setNow(1_000L + controller.delayMs)
            assertTrue(controller.decide().measuringAgain)
            assertFalse(
                controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURED)).measuringAgain,
            )
        }
    }

    /** The last-track line appears at first album listing and goes when the person picks a track. */
    @Test
    fun lastTrackLineShowsAtFirstAlbumAndGoesWhenTrackPicked() {
        withController { controller, _ ->
            controller.observe(KeystoreNoticeEvent.LaunchFolderReopened)
            assertTrue(controller.observe(KeystoreNoticeEvent.FirstAlbumListed).lastTrackNotReopened)
            assertFalse(controller.observe(KeystoreNoticeEvent.TrackPicked).lastTrackNotReopened)
        }
    }

    /** The last-track line is absent when the secret already opened before the first album listed. */
    @Test
    fun lastTrackLineStaysHiddenWhenSecretOpenedFirst() {
        withController { controller, _ ->
            controller.observe(KeystoreNoticeEvent.LaunchFolderReopened)
            controller.observe(KeystoreNoticeEvent.SecretOpened)
            assertFalse(controller.observe(KeystoreNoticeEvent.FirstAlbumListed).lastTrackNotReopened)
        }
    }

    /** The settings line shows when no keystore answered and goes when a keystore answers. */
    @Test
    fun noKeystoreLineShowsOnUnreachableAndGoesWhenKeystoreAnswers() {
        withController { controller, _ ->
            assertTrue(
                controller.observe(KeystoreNoticeEvent.KeystoreAnswered(KeystoreAnswerKind.UNREACHABLE)).noKeyring,
            )
            assertFalse(
                controller.observe(KeystoreNoticeEvent.KeystoreAnswered(KeystoreAnswerKind.OPENED)).noKeyring,
            )
        }
    }

    /** Android's three answers never show the waiting-for-keyring notice even after its delay. */
    @Test
    fun androidAnswersNeverShowWaitingForKeyring() {
        withController { controller, setNow ->
            controller.observe(KeystoreNoticeEvent.FolderOpened)
            controller.observe(KeystoreNoticeEvent.KeystoreAnswered(KeystoreAnswerKind.LOST))
            controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.WAITING))
            setNow(1_000L + controller.delayMs)
            assertFalse(controller.decide().waitingForKeyring)
        }
    }

    /** Screen rows are measuring while a visible row lacks a peak and measured once all have one. */
    @Test
    fun screenRowsReportMeasuringThenMeasured() {
        assertEquals(KeystoreScreenRows.MEASURED, screenRowsOf(emptyList()))
        assertEquals(
            KeystoreScreenRows.MEASURING,
            screenRowsOf(listOf(TrackMeasure(durationSec = 1.0, peakDbtp = null))),
        )
        assertEquals(
            KeystoreScreenRows.MEASURED,
            screenRowsOf(listOf(TrackMeasure(durationSec = 1.0, peakDbtp = -1.2, peakExact = true))),
        )
    }

    /** Both player notices show as indefinite warning pills and clear when the decision clears. */
    @Test
    fun feedbackMessagesShowAsWarningNoticesUntilCleared() {
        /** Clock value the feedback host reads while this case moves it. */
        var nowMs: Long = 2_000L
        /** Feedback host the sync function updates. */
        val feedback = FeedbackHostState(clockMs = { nowMs })
        syncKeystoreFeedback(
            decision = KeystoreNoticeDecision(measuringAgain = true, lastTrackNotReopened = true),
            feedback = feedback,
        )
        /** Visible messages keyed by their stable feedback id. */
        val visible: Map<String, FeedbackMessage> = feedback.queue.visible().associateBy { message -> message.id }
        assertEquals(setOf(KEYSTORE_MEASURING_AGAIN_FEEDBACK_ID, KEYSTORE_LAST_TRACK_FEEDBACK_ID), visible.keys)
        assertTrue(
            visible.values.all { message ->
                message.kind == FeedbackKind.KEYSTORE_NOTICE || message.kind == FeedbackKind.KEYSTORE_LINE
            },
        )
        assertTrue(visible.values.all { message -> message.glyph == FeedbackGlyph.WARNING })
        assertEquals(KEYSTORE_NOTICE_LAST_TRACK_TEXT, visible.getValue(KEYSTORE_LAST_TRACK_FEEDBACK_ID).text)
        nowMs += Long.MAX_VALUE / 4L
        assertEquals(2, feedback.queue.expire(nowMs).visible().size)
        syncKeystoreFeedback(decision = KeystoreNoticeDecision.HIDDEN, feedback = feedback)
        assertTrue(feedback.queue.visible().isEmpty())
    }
}
