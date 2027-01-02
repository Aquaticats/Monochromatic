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

// What:     `import androidx.compose.ui.test.*` brings in the rule, the node finders, the focus checks, the keys and
//           the mouse.
// Why:      The cases render the production host, walk focus with Tab as a person does and move a real pointer over
//           the pill.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText, onRoot, pressKey, assertIsFocused } from "compose/ui/test";
// ```
import androidx.compose.ui.test.SemanticsMatcher
import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.test.core.app.ApplicationProvider
import org.robolectric.Shadows.shadowOf
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.pressKey

// What:     `Key` names a keyboard key, `InputMode` says whether the person is touching or typing,
//           `InputModeManager` switches between the two, `LocalInputModeManager` hands the composition's manager to
//           the case, and `SemanticsActions` names what a node can be asked to do.
// Why:      A button takes keyboard focus only in keyboard input, and the test rule starts in touch input.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: a browser button takes focus however the person last used the page.
// ```
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsActions

// What:     `import androidx.compose.material3.MaterialTheme` provides the theme roles the host draws with.
// Why:      The host reads its colours from the theme, so the case renders it inside one as the activity does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, the queue and the tags the case reads; the case opens no
//           library, so the area under the pill is the one of a player without tracks.
// Why:      The case drives the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, ReportingAudioEngine, TRACK_LIST_PLACEHOLDER_TAG } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.FEEDBACK_NOTICE_DURATION_MS
import dev.monochromatic.musicplayer.core.FEEDBACK_UNDO_DURATION_MS
import dev.monochromatic.musicplayer.core.TRASH_UNDO_ACTION_LABEL
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.feedbackDismissDescription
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
import org.junit.Assert.assertTrue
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

    // What:     `private lateinit var inputModes: InputModeManager` is a field that is filled later, by the first
    //           composition. `lateinit` promises a value before the first read.
    // Why:      Only code inside the composition can get the manager, and the focus case needs it afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inputModes!: InputModeManager;
    // ```
    /** Input-mode manager of the rendered host, captured by [showHost]. */
    private lateinit var inputModes: InputModeManager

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
            inputModes = LocalInputModeManager.current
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

    // What:     `private fun pressTab()` presses the Tab key once and waits until the screen settled.
    // Why:      Tab is how a person with a keyboard reaches the pill and leaves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pressTab = async () => { await user.tab(); };
    // ```
    /** Presses Tab once on the host and waits for what follows. */
    private fun pressTab() {
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun tabOntoUndo()` presses Tab until the pill's Undo control has focus, at most once for each
    //           node that can be asked to take focus. `&&` and `!` mean what they mean in TS, and `and` joins two
    //           node conditions.
    // Why:      The limit comes from the screen itself, so a walk that never reaches Undo ends and fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < focusTargets.length && document.activeElement !== undo; i++) await user.tab();
    // ```
    /** Walks focus with Tab onto the pill's Undo control and fails when a whole round does not reach it. */
    private fun tabOntoUndo() {
        /** How many nodes on screen can be asked to take focus, which bounds one round of Tab. */
        val targets: Int = composeTestRule
            .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.RequestFocus))
            .fetchSemanticsNodes()
            .size
        /** Tab presses made so far. */
        var presses = 0
        while (presses < targets && !undoHasFocus()) {
            pressTab()
            presses += 1
        }
        composeTestRule.onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL).assertIsFocused()
    }

    // What:     `private fun undoHasFocus(): Boolean` asks whether a focused node on screen reads as the Undo label.
    // Why:      The walk stops on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const undoHasFocus = (): boolean => document.activeElement === undo;
    // ```
    /** True when the pill's Undo control holds focus. */
    private fun undoHasFocus(): Boolean = composeTestRule
        .onAllNodes(isFocused() and hasContentDescription(TRASH_UNDO_ACTION_LABEL))
        .fetchSemanticsNodes()
        .isNotEmpty()

    // What:     `fun focusInsideThePillHoldsItsTimeAndLeavingStartsItOver` checks the signal and the release.
    // Why:      D8 as amended on 2026-12-04 stops the pill's visible time while keyboard focus is inside it and gives
    //           the whole visible time again once focus has left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("focus in the pill holds it and leaving starts it over", () => { ... });
    // ```
    /**
     * Confirms focus that Tab moved onto the pill's Undo control holds the timer, also on its Dismiss control, and that
     * focus leaving the pill restarts the whole time.
     */
    @Test
    fun focusInsideThePillHoldsItsTimeAndLeavingStartsItOver() {
        showHost()
        showTrashUndo()
        assertEquals(
            "the pill is timed from the clock value it was shown at",
            START_MS + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
        // In touch input a button refuses focus. Android leaves touch input on the first Tab before the app sees the
        // key, which the test's injected keys pass by, so the case switches the input mode itself.
        composeTestRule.runOnIdle { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        tabOntoUndo()
        assertNull("a pill whose Undo control holds focus schedules no expiry", feedback.queue.nextExpiryMs())
        /** The control after Undo inside the same pill. */
        val dismiss = composeTestRule.onNodeWithContentDescription(feedbackDismissDescription(FeedbackKind.UNDO))
        pressTab()
        dismiss.assertIsFocused()
        assertNull("a pill whose Dismiss control holds focus schedules no expiry", feedback.queue.nextExpiryMs())
        nowMs = START_MS + FEEDBACK_UNDO_DURATION_MS
        assertEquals(
            "a pill held past its time is still drawn",
            listOf(trashUndoMessage(inventedTrashRecord()).id),
            feedback.queue.expire(nowMs).visible().map { message -> message.id },
        )
        pressTab()
        dismiss.assertIsNotFocused()
        composeTestRule.onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL).assertIsNotFocused()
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
        composeTestRule.onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL).performMouseInput { moveTo(center) }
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
        // Moving the pointer to the window's top-left corner rather than onto a named page part: what the case
        // checks is only that the pointer left the pill, whichever page stands under it now. In the generated
        // window that page is the window itself, and the corner is off every pill in both frames.
        composeTestRule.onRoot().performMouseInput { moveTo(androidx.compose.ui.geometry.Offset.Zero) }
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once the pointer left the pill",
            nowMs + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }

    /**
     * What: Replace the text of a notice while the pointer rests on it.
     * Why: Keeping the same id and text width ensures only the queue entry changes.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const shownAgain = { ...shown, text: "Reading Track 04" };
     * ```
     */
    @Test
    fun aNoticeShownAgainUnderTheSameIdWhileThePointerIsOnItStaysHeld() {
        showHost()
        val shown = FeedbackMessage(
            id = "reading",
            text = "Reading Track 03",
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        // Reuse the id to keep the original surface under the pointer.
        val shownAgain = shown.copy(text = "Reading Track 04")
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
        // The same corner as the pointer-leaving case: only that the pointer left the notice under test.
        composeTestRule.onRoot().performMouseInput { moveTo(androidx.compose.ui.geometry.Offset.Zero) }
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once the pointer left the notice",
            nowMs + FEEDBACK_NOTICE_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }

    // What:     `private fun startScreenReader()` switches Robolectric's accessibility service on, with explore by touch.
    // Why:      Compose sends accessibility events, and accepts the screen reader's focus, only while a screen reader
    //           runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startScreenReader = () => { fakeAccessibility.enabled = true; fakeAccessibility.touchExploration = true; };
    // ```
    /** Makes the device answer as one with TalkBack running. */
    private fun startScreenReader() {
        /** The platform's accessibility service of the test application. */
        val manager: AccessibilityManager = ApplicationProvider.getApplicationContext<Context>()
            .getSystemService(AccessibilityManager::class.java)
        shadowOf(manager).setEnabled(true)
        shadowOf(manager).setTouchExplorationEnabled(true)
        shadowOf(manager).setEnabledAccessibilityServiceList(listOf(AccessibilityServiceInfo()))
    }

    // What:     `private fun SemanticsNodeInteraction.takeScreenReaderFocus()` is an extension function, a method added
    //           to the finder's type from outside. It asks the drawn view for accessibility focus on the found node,
    //           which is the call TalkBack makes.
    // Why:      The test rule has no action for the screen reader's focus, which is not the keyboard's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takeScreenReaderFocus = (node) => view.nodeProvider.performAction(node.id, "ACCESSIBILITY_FOCUS");
    // ```
    /** Gives this node the screen reader's focus, and fails when the view refuses it. */
    private fun SemanticsNodeInteraction.takeScreenReaderFocus() {
        /** The found node, whose id is its virtual view id in the accessibility tree. */
        val node = fetchSemanticsNode()
        composeTestRule.runOnIdle {
            /** The view Compose draws into, which answers accessibility requests. */
            val view: View = (node.root as ViewRootForTest).view
            assertTrue(
                "the view gives the node the screen reader's focus",
                view.accessibilityNodeProvider.performAction(
                    node.id,
                    AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS,
                    null,
                ),
            )
        }
        composeTestRule.waitForIdle()
    }

    /**
     * Confirms the screen reader's focus on the pill's text, its Undo control or its Dismiss control holds the timer,
     * and
     * that focus leaving the pill starts the whole time again.
     */
    @Test
    fun theScreenReadersFocusInsideThePillHoldsItsTimeAndLeavingStartsItOver() {
        startScreenReader()
        showHost()
        showTrashUndo()
        /** The production Undo message the pill draws, whose text the case focuses. */
        val message = trashUndoMessage(inventedTrashRecord())
        /** The control that closes the pill. */
        val dismiss = composeTestRule.onNodeWithContentDescription(feedbackDismissDescription(FeedbackKind.UNDO))
        /** The message's words. */
        val words = composeTestRule.onNodeWithText(message.text)
        /** The pill's Undo control. */
        val undo = composeTestRule.onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL)
        for (part in listOf(words, undo, dismiss)) {
            part.takeScreenReaderFocus()
            assertNull("a pill with the screen reader inside schedules no expiry", feedback.queue.nextExpiryMs())
        }
        nowMs = START_MS + FEEDBACK_UNDO_DURATION_MS
        assertEquals(
            "a pill held past its time is still drawn",
            listOf(message.id),
            feedback.queue.expire(nowMs).visible().map { visible -> visible.id },
        )
        composeTestRule.onNodeWithContentDescription("Settings").takeScreenReaderFocus()
        assertEquals(
            "the whole visible time starts again once the screen reader left the pill",
            nowMs + FEEDBACK_UNDO_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }
}
