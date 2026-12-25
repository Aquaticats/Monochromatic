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
import dev.monochromatic.musicplayer.core.KeystoreAnswerKind
import dev.monochromatic.musicplayer.core.KeystoreNoticeController
import dev.monochromatic.musicplayer.core.KeystoreNoticeEvent
import dev.monochromatic.musicplayer.core.KeystoreScreenRows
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
            assertTrue(controller.observe(KeystoreNoticeEvent.LastTrackStayedSealed).lastTrackNotReopened)
            assertFalse(controller.observe(KeystoreNoticeEvent.TrackPicked).lastTrackNotReopened)
        }
    }

    /** A key lost for good: a secret opens, the last track's sealed name still does not, and the line says so. */
    @Test
    fun lastTrackLineShowsThoughAnotherSecretOpened() {
        withController { controller, _ ->
            controller.observe(KeystoreNoticeEvent.LaunchFolderReopened)
            controller.observe(KeystoreNoticeEvent.SecretOpened)
            assertTrue(controller.observe(KeystoreNoticeEvent.LastTrackStayedSealed).lastTrackNotReopened)
        }
    }

    /** Measuring again, timed or shown for one folder, is not said for the folder chosen next. */
    @Test
    fun measuringAgainDoesNotFollowToAnotherFolder() {
        for (shownBeforeTheChange in listOf(false, true)) {
            withController { controller, setNow ->
                controller.folderListed("first")
                controller.observe(KeystoreNoticeEvent.FolderOpened)
                controller.observe(KeystoreNoticeEvent.NewGenerationStarted(olderExists = true))
                controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURING))
                if (shownBeforeTheChange) {
                    setNow(1_000L + controller.delayMs)
                    assertTrue(controller.decide().measuringAgain)
                }
                controller.observe(KeystoreNoticeEvent.FolderOpened)
                assertFalse(controller.folderListed("second").measuringAgain)
                setNow(1_000L + controller.delayMs)
                assertFalse(controller.decide().measuringAgain)
            }
        }
    }

    /** The same folder listed again keeps what is timed for it. */
    @Test
    fun measuringAgainStaysForTheSameFolderListedAgain() {
        withController { controller, setNow ->
            controller.folderListed("first")
            controller.observe(KeystoreNoticeEvent.NewGenerationStarted(olderExists = true))
            controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURING))
            controller.folderListed("first")
            setNow(1_000L + controller.delayMs)
            assertTrue(controller.decide().measuringAgain)
        }
    }

    /** Rows told before another folder was listed still count for a generation reported after. */
    @Test
    fun rowsReportedStayAfterAnotherFolder() {
        withController { controller, setNow ->
            controller.folderListed(null)
            controller.observe(KeystoreNoticeEvent.RowsChanged(rows = KeystoreScreenRows.MEASURING))
            controller.folderListed("second")
            controller.observe(KeystoreNoticeEvent.NewGenerationStarted(olderExists = true))
            setNow(1_000L + controller.delayMs)
            assertTrue(controller.decide().measuringAgain)
        }
    }

    /** The line about the launch's last track goes when another folder is chosen. */
    @Test
    fun lastTrackLineGoesWithAnotherFolder() {
        withController { controller, _ ->
            controller.folderListed("first")
            controller.observe(KeystoreNoticeEvent.LaunchFolderReopened)
            controller.observe(KeystoreNoticeEvent.LastTrackStayedSealed)
            assertFalse(controller.folderListed("second").lastTrackNotReopened)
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
}
