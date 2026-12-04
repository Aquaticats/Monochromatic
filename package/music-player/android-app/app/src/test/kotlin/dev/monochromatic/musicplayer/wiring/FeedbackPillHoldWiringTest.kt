// What:     `package dev.monochromatic.musicplayer.wiring` places this case beside the other cases that render the real
//           player host.
// Why:      The pause of D8's amendment is decided by the queue but started by a focus signal inside the pill, and only
//           the real overlay says whether a focused control inside the pill reaches the queue.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.ui.test.*` brings in the rule, the node finders, the focus action and the mouse.
// Why:      The case renders the production host, asks Compose where focus is and moves a real pointer over the pill.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText, onNodeWithTag, requestFocus } from "compose/ui/test";
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.requestFocus

// What:     `import androidx.compose.material3.MaterialTheme` provides the theme roles the host draws with.
// Why:      The host reads its colours from the theme, so the case renders it inside one as the activity does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, the queue and the tags the case reads.
// Why:      The case drives the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, ReportingAudioEngine, TRACK_LIST_TAG } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.FEEDBACK_NOTICE_DURATION_MS
import dev.monochromatic.musicplayer.core.FEEDBACK_UNDO_DURATION_MS
import dev.monochromatic.musicplayer.core.TRASH_UNDO_ACTION_LABEL
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trackDetailsMessage
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.playerHost

// What:     `import org.junit.*` brings in the assertion, the rule and the test annotations.
// Why:      One case renders the host once, focuses the pill's own control and reads the queue it left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `private const val START_MS: Long = 1_000L` is the clock value at which the case shows its message.
// Why:      A non-zero start proves that the expiry the case reads is the show time plus the visible time.
//
// In TS you'd write (pseudocode):
// ```ts
// const START_MS = 1000;
// ```
private const val START_MS: Long = 1_000L

// What:     `private const val INVENTED_TRACK_BYTES: Long = 1_536L` is the size the case's File details notice names.
// Why:      One fixed size keeps the two notices' texts the same length, so the notice the pointer rests on keeps its
//           width when the second one replaces it and the pointer is still over it.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_TRACK_BYTES = 1536;
// ```
private const val INVENTED_TRACK_BYTES: Long = 1_536L

// What:     `class FeedbackPillHoldWiringTest` groups the cases where a signal inside the pill reaches the queue.
// Why:      The overlay reports that the pill is in use and the host stops its timer, and no pure function can answer
//           whether a focused Undo control is reported at all.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the pill's visible time while it is in use", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [playerHost] and asserts that focus inside the pill or the pointer over it holds the queue's timer. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FeedbackPillHoldWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine, so no native library or audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], which owns the library the host draws. */
    private val controller = PlayerController(engine)

    /** Clock value in milliseconds that the feedback host reads, which the case moves itself. */
    private var nowMs: Long = START_MS

    /** Feedback queue the host draws, timed by [nowMs] so the case reads its expiry without waiting. */
    private val feedback = FeedbackHostState(clockMs = { nowMs })

    // What:     `private fun inventedTrashRecord()` builds the record whose Undo message the case shows.
    // Why:      The message text and action label are then the production ones for a real record, not a hand-written
    //           stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inventedTrashRecord = () => ({ id: "invented-trash", displayName: "Track 03.mp3", ... });
    // ```
    /** One invented trash record over a file that does not exist, with no cache copy behind it. */
    private fun inventedTrashRecord(): TrashRecord = TrashRecord(
        id = "invented-trash",
        displayName = "Track 03.mp3",
        route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
        trackUri = "content://invented/alpha/3",
        treeUri = null,
        parentDocumentId = null,
        mimeType = "audio/mpeg",
        copyPath = null,
        sizeBytes = 0L,
    )

    // What:     `private fun fileDetailsNotice(fileName)` builds the production File details notice of one invented track.
    // Why:      File details keeps one id for every track (`TRACK_DETAILS_ID`), so two of its notices show whether a
    //           message that appears again under the same id keeps the stop the user gave it; the case reads the
    //           production message rather than a hand-written stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileDetailsNotice = (fileName) => trackDetailsMessage({ fileName, sizeBytes: 1536, displayPath: "invented-library/Abba/1" });
    // ```
    /** Production File details notice of the invented track named [fileName], with its size and folder. */
    private fun fileDetailsNotice(fileName: String): FeedbackMessage = trackDetailsMessage(
        fileName = fileName,
        sizeBytes = INVENTED_TRACK_BYTES,
        displayPath = "invented-library/Abba/1",
    )

    // What:     `private fun showHost()` renders the real host and waits for its first frames.
    // Why:      The pill is drawn by the host, so its controls exist only once the host has composed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showHost = () => { render(<MaterialTheme><playerHost .../></MaterialTheme>); waitForIdle(); };
    // ```
    /** Renders [playerHost] over [controller] on the folded cover and waits until its first frames are composed. */
    private fun showHost() {
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun showTrashUndo()` shows the production Undo message through the host.
    // Why:      A trash move is the one path that offers Undo, and its message carries the action label the case focuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showTrashUndo = () => { runOnIdle(() => feedback.showFeedback(trashUndoMessage(record))); waitForIdle(); };
    // ```
    /** Shows the production Undo message of [inventedTrashRecord] and waits for the frame it appears in. */
    private fun showTrashUndo() {
        composeTestRule.runOnIdle { feedback.showFeedback(trashUndoMessage(inventedTrashRecord())) }
        composeTestRule.waitForIdle()
    }

    // What:     `fun focusInsideThePillHoldsItsTimeAndLeavingStartsItOver` checks the signal and the release.
    // Why:      D8 as amended on 2026-12-04 stops the pill's visible time while keyboard focus is inside it and gives
    //           the whole visible time again once focus has left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("focus in the pill holds it and leaving starts it over", () => { ... });
    // ```
    /** Confirms focus on the pill's Undo control holds the timer and that focus leaving restarts the whole time. */
    @Test
    fun focusInsideThePillHoldsItsTimeAndLeavingStartsItOver() {
        showHost()
        showTrashUndo()
        assertEquals(
            "the pill is timed from the clock value it was shown at",
            START_MS + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
        composeTestRule.onNodeWithText(TRASH_UNDO_ACTION_LABEL).requestFocus()
        composeTestRule.waitForIdle()
        assertNull(
            "a pill whose Undo control holds focus schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
        assertEquals(FeedbackKind.UNDO, feedback.queue.visible().single().kind)
        nowMs = START_MS + FEEDBACK_UNDO_DURATION_MS
        assertEquals(
            "a pill held past its time is still drawn",
            listOf(trashUndoMessage(inventedTrashRecord()).id),
            feedback.queue.expire(nowMs).visible().map { message -> message.id },
        )
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).requestFocus()
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once focus left the pill",
            nowMs + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }

    // What:     `fun thePointerOverThePillHoldsItsTimeAndLeavingStartsItOver` moves the pointer onto the pill's text, then
    //           onto its own Undo control, then off the pill.
    // Why:      D8 as amended on 2026-12-04 stops the pill's visible time while the pointer is anywhere over it, and a
    //           control inside the pill takes the pointer's hover for itself, so the move onto `Undo` must keep the
    //           stop; the whole visible time starts again once the pointer has left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the pointer over the pill holds it and leaving starts it over", () => { ... });
    // ```
    /** Confirms the pointer over the pill's text and its Undo control holds the timer, and leaving restarts it. */
    @Test
    fun thePointerOverThePillHoldsItsTimeAndLeavingStartsItOver() {
        showHost()
        showTrashUndo()
        /** The production Undo message the pill draws, whose text and id the case reads. */
        val message = trashUndoMessage(inventedTrashRecord())
        composeTestRule.onNodeWithText(message.text).performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        assertNull(
            "a pill under the pointer on its text schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
        composeTestRule.onNodeWithText(TRASH_UNDO_ACTION_LABEL).performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        assertNull(
            "a pill under the pointer on its Undo control schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
        nowMs = START_MS + FEEDBACK_UNDO_DURATION_MS
        assertEquals(
            "a pill held past its time is still drawn",
            listOf(message.id),
            feedback.queue.expire(nowMs).visible().map { visible -> visible.id },
        )
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once the pointer left the pill",
            nowMs + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }

    // What:     `fun aNoticeShownAgainUnderTheSameIdWhileThePointerIsOnItStaysHeld` shows the File details notice of one
    //           track, rests the pointer on it, then shows it again for another track.
    // Why:      D8 as amended on 2026-12-04 stops the pill's visible time while the pointer is over it, and File details
    //           keeps one id for every track, so the overlay keeps the surface the pointer is on and nothing inside it
    //           changes by itself; the queue's fresh entry for that id would otherwise expire under the pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a notice shown again under the same id stays held", () => { ... });
    // ```
    /** Confirms the message that replaces a pill under the pointer, under the same id, is held too. */
    @Test
    fun aNoticeShownAgainUnderTheSameIdWhileThePointerIsOnItStaysHeld() {
        showHost()
        /** The File details notice the case rests the pointer on. */
        val shown: FeedbackMessage = fileDetailsNotice("Track 03.mp3")
        /** The File details notice that replaces it for another track, under the same id. */
        val shownAgain: FeedbackMessage = fileDetailsNotice("Track 04.mp3")
        assertEquals(
            "File details names every track by the one id",
            shown.id,
            shownAgain.id,
        )
        composeTestRule.runOnIdle { feedback.showFeedback(shown) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG).performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        assertNull(
            "a notice under the pointer schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
        composeTestRule.runOnIdle { feedback.showFeedback(shownAgain) }
        composeTestRule.waitForIdle()
        assertEquals("the notice the pointer is on is the one just shown", listOf(shownAgain), feedback.queue.visible())
        assertNull(
            "a notice shown again under the same id while the pointer is on it stays held",
            feedback.queue.nextExpiryMs(),
        )
        nowMs = START_MS + FEEDBACK_NOTICE_DURATION_MS
        assertEquals(
            "a notice held past its time is still drawn",
            listOf(shownAgain),
            feedback.queue.expire(nowMs).visible(),
        )
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once the pointer left the notice",
            nowMs + FEEDBACK_NOTICE_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }
}
