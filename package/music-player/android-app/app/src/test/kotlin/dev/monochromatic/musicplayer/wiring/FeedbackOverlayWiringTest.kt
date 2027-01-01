// What:     `package ...wiring` places this case beside the other cases that render the real player host.
// Why:      The message overlay is judged by what a listener meets on the drawn screen, not by a helper behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.material3.MaterialTheme` supplies the theme roles the host draws with.
// Why:      The host reads its colours from the theme, so the case renders it inside one as the activity does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.ui.input.InputMode` and `InputModeManager` switch the screen into keyboard input.
// Why:      A button takes keyboard focus only in keyboard input, and the test rule starts in touch input.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: a browser button takes focus however the person last used the page.
// ```
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager

// What:     `import androidx.compose.ui.platform.LocalInputModeManager` hands the composition's input mode to the case.
// Why:      The focus case needs the manager afterwards to ask for keyboard input.
//
// In TS you'd write (pseudocode):
// ```ts
// const inputModes = useContext(InputModeContext);
// ```
import androidx.compose.ui.platform.LocalInputModeManager

// What:     `import androidx.compose.ui.semantics.SemanticsActions` names the actions a semantics node offers.
// Why:      The long message case reads the layout the real text drew through its own action.
//
// In TS you'd write (pseudocode):
// ```ts
// // dom node.getBoundingClientRect() reads the drawn geometry.
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What:     `import androidx.compose.ui.semantics.SemanticsProperties` names the semantics fields a node carries.
// Why:      The long message case reads the node's text and placed bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// // dom node.textContent and getBoundingClientRect().
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What:     `import androidx.compose.ui.test.SemanticsMatcher` builds predicates over drawn nodes.
// Why:      The focus walk finds the node whose spoken description is the dismiss control.
//
// In TS you'd write (pseudocode):
// ```ts
// import { queryAllByRole } from "@testing-library/react";
// ```
import androidx.compose.ui.test.SemanticsMatcher

// What:     `import androidx.compose.ui.test.getUnclippedBoundsInRoot` reads where a node was placed.
// Why:      The long message case compares the card's height for one line and four lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const rect = element.getBoundingClientRect();
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot

// What:     `import androidx.compose.ui.test.hasContentDescription` finds a node by what a screen reader reads.
// Why:      The dismiss control is found by its spoken description, as a screen reader hears it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getByLabelText } from "@testing-library/react";
// ```
import androidx.compose.ui.test.hasContentDescription

// What:     `import androidx.compose.ui.test.isFocused` matches the node that holds keyboard focus.
// Why:      The focus walk ends when the error card's dismiss control has the keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.activeElement === element.
// ```
import androidx.compose.ui.test.isFocused

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` gives each case an empty activity to render in.
// Why:      The wiring case renders the real host in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render } from "@testing-library/react";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onAllNodes` finds every node matching a predicate.
// Why:      Bounding a Tab walk needs the count of all focus targets on the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.querySelectorAll("*").
// ```
import androidx.compose.ui.test.onAllNodes

// What:     `import androidx.compose.ui.test.onAllNodesWithTag` finds every node carrying a written id.
// Why:      The message text is located by its part tag even though several nodes share the card.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.querySelectorAll(`[data-testid="${tag}"]`).
// ```
import androidx.compose.ui.test.onAllNodesWithTag

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds the one card box carrying a test tag.
// Why:      The long message case measures the card's own height.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.querySelector(`[data-testid="${tag}"]`).
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.test.onRoot` sends keys to the whole rendered screen.
// Why:      Tab moves focus through the screen's focus host.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab" }));
// ```
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.test.performKeyInput` delivers key presses to a node.
// Why:      The focus walk presses Tab the way a person does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { userEvent } from "@testing-library/user-event";
// ```
import androidx.compose.ui.test.performKeyInput

// What:     `import androidx.compose.ui.test.performTouchInput` delivers finger touches to a node.
// Why:      The held-finger case presses down on the message and lifts the finger.
//
// In TS you'd write (pseudocode):
// ```ts
// // element.dispatchEvent(new PointerEvent("pointerdown"));
// ```
import androidx.compose.ui.test.performTouchInput

// What:     `import androidx.compose.ui.test.pressKey` names one keyboard key.
// Why:      The focus walk moves with Tab.
//
// In TS you'd write (pseudocode):
// ```ts
// // keyboard.press("Tab").
// ```
import androidx.compose.ui.test.pressKey

// What:     `import androidx.compose.ui.unit.DpRect` is one node's placed box in dp.
// Why:      The card height is compared as a dp rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// // DOMRect.
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import androidx.compose.ui.input.key.Key` names the keyboard keys the case presses.
// Why:      Tab is how a person with a keyboard reaches the error card's dismiss control.
//
// In TS you'd write (pseudocode):
// ```ts
// // "Tab" is the key string.
// ```
import androidx.compose.ui.input.key.Key

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, the queue and the tags the cases read.
// Why:      The cases drive the production host, so they name its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, ReportingAudioEngine } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.feedbackDismissDescription
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.feedbackPartTag
import dev.monochromatic.musicplayer.playerHost

// What:     `import dev.monochromatic.musicplayer.core.*` brings in the message model and its labels.
// Why:      The cases show production messages and read the labels they speak.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackKind, FeedbackMessage, FEEDBACK_NOTICE_DURATION_MS } from "core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FEEDBACK_NOTICE_DURATION_MS
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage

// What:     `import org.junit.*` brings in the assertions, the rule and the test annotations.
// Why:      One case renders the host once, acts as a listener does and reads what followed.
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

// What:     `private const val START_MS: Long = 1_000L` is the clock value at which the cases show a message.
// Why:      A non-zero start proves that the expiry read is the show time plus the visible time.
//
// In TS you'd write (pseudocode):
// ```ts
// const START_MS = 1000;
// ```
private const val START_MS: Long = 1_000L

// What:     `private const val LONG_MESSAGE_ID: String` names the long notice under test.
// Why:      The case reads its text node by the part tag the id makes.
//
// In TS you'd write (pseudocode):
// ```ts
// const LONG_MESSAGE_ID = "reading-long";
// ```
private const val LONG_MESSAGE_ID: String = "reading-long"

// What:     `private const val ONE_LINE_TEXT` and `FOUR_LINE_TEXT` are the two message texts compared.
// Why:      Only the line count differs, so the card height follows the number of lines a listener must read.
//
// In TS you'd write (pseudocode):
// ```ts
// const ONE_LINE_TEXT = "Reading Track 03";
// const FOUR_LINE_TEXT = "Line one\nLine two\nLine three\nLine four";
// ```
private const val ONE_LINE_TEXT: String = "Reading Track 03"
private const val FOUR_LINE_TEXT: String = "Line one\nLine two\nLine three\nLine four"

// What:     `class FeedbackOverlayWiringTest` groups the cases of what a listener meets on the message overlay.
// Why:      Every case renders the real host, shows a real message and reads the drawn screen or the queue it left.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the message overlay a listener meets", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [playerHost] and checks the feedback messages through what the screen shows and the queue holds. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FeedbackOverlayWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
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

    /** Input-mode manager of the rendered host, captured by [showHost]. */
    private lateinit var inputModes: InputModeManager

    // What:     `private fun showHost()` renders the real host and waits for its first frames.
    // Why:      The overlay is drawn by the host, so its nodes exist only once the host has composed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showHost = () => { render(<MaterialTheme><playerHost .../></MaterialTheme>); waitForIdle(); };
    // ```
    /** Renders [playerHost] over [controller] and waits until its first frames are composed. */
    private fun showHost() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            MaterialTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun showMessage(message)` puts one message into the queue the host reads.
    // Why:      The case then reads the screen the real host drew for that message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showMessage = (message) => { runOnIdle(() => feedback.showFeedback(message)); waitForIdle(); };
    // ```
    /** Shows [message] through the queue the host reads and waits for the frame it appears in. */
    private fun showMessage(message: FeedbackMessage) {
        composeTestRule.runOnIdle { feedback.showFeedback(message) }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun pressTab()` presses Tab once and waits until the screen settled.
    // Why:      Tab is how a person with a keyboard reaches the message's dismiss control.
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

    // What:     `private fun hasFocusedDismiss(kind)` asks whether the dismiss control for [kind] holds focus.
    // Why:      The Tab walk ends on the control a person reaches and activates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasFocusedDismiss = (kind) => document.activeElement === getByLabelText(dismissText(kind));
    // ```
    /** True when the dismiss control whose spoken description names [kind] holds keyboard focus. */
    private fun hasFocusedDismiss(kind: FeedbackKind): Boolean = composeTestRule
        .onAllNodes(isFocused() and hasContentDescription(feedbackDismissDescription(kind)))
        .fetchSemanticsNodes()
        .isNotEmpty()

    // What:     `@Test fun aFingerOnThePillHoldsItsTimeAndLiftingRestartsIt()` presses a finger down on the notice
    //           and lifts it later.
    // Why:      A touch is the normal way a person reads a message on a phone, and the visible time must stop while
    //           the finger rests on the pill and start over once it lifts (D8 as amended on 2026-12-04).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a finger on the pill holds its time", () => {
    //   render(host); show(notice); fireEvent.pointerDown(getCard());
    //   expect(queue.nextExpiryMs()).toBeNull();
    // });
    // ```
    /** Confirms a finger held on the pill stops its visible time and lifting the finger starts it over. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFingerOnThePillHoldsItsTimeAndLiftingRestartsIt() {
        showHost()
        /** The notice the case holds under a finger. */
        val notice = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = ONE_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showMessage(notice)
        assertEquals(
            "the notice is timed from the clock value it was shown at",
            START_MS + FEEDBACK_NOTICE_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
        composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        assertNull(
            "a pill with a finger down on it schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
        nowMs = START_MS + FEEDBACK_NOTICE_DURATION_MS
        assertEquals(
            "a pill held under a finger past its time is still drawn",
            listOf(notice),
            feedback.queue.expire(nowMs).visible(),
        )
        composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .performTouchInput { up() }
        composeTestRule.waitForIdle()
        assertEquals(
            "the whole visible time starts again once the finger lifted",
            nowMs + FEEDBACK_NOTICE_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
    }

    // What:     `@Test fun aLongNoticeIsDrawnWholeAndGrowsItsCard()` shows a four-line notice and reads the text layout.
    // Why:      The shared overlay grows a message with its text so nothing a file or folder is named is cut off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a long notice is drawn whole", () => {
    //   show(oneLine); const short = cardHeight();
    //   show(fourLines); const long = cardHeight();
    //   expect(long).toBeGreaterThan(short + lineHeight);
    // });
    // ```
    /** Confirms a four-line notice keeps all four lines and its card grows by the extra lines. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongNoticeIsDrawnWholeAndGrowsItsCard() {
        showHost()
        /** The one-line notice whose card height is the control. */
        val oneLine = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = ONE_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showMessage(oneLine)
        /** Height in dp of the card that holds the one-line notice. */
        val shortCard: DpRect = composeTestRule
            .onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** The four-line notice drawn in the same place. */
        val fourLines = oneLine.copy(text = FOUR_LINE_TEXT)
        showMessage(fourLines)
        /** Height in dp of the card that holds the four-line notice. */
        val longCard: DpRect = composeTestRule
            .onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Text node of the four-line notice, found by the part tag its id makes. */
        val textNode = composeTestRule
            .onAllNodesWithTag(feedbackPartTag(LONG_MESSAGE_ID), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .first { node -> node.config.contains(SemanticsProperties.Text) }
        /** Results the drawn text layout hands back through its semantics action. */
        val layouts: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        textNode.config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        /** The layout the real text painted. */
        val layout = layouts.single()
        assertEquals("every line of the notice is drawn", FOUR_LINE_TEXT.count { line -> line == '\n' } + 1, layout.lineCount)
        assertEquals(
            "the last line is not cut with an ellipsis",
            layout.layoutInput.text.length,
            layout.getLineEnd(layout.lineCount - 1),
        )
        /** Height in dp of one drawn body line of the notice. */
        val lineHeight: Float = layout.size.height.toFloat() / layout.lineCount / composeTestRule.density.density
        /** Growth in dp of the card from one line to four. */
        val growth: Float = (longCard.bottom - longCard.top).value - (shortCard.bottom - shortCard.top).value
        assertTrue(
            "the card grows by the extra lines: $growth dp for a $lineHeight dp line",
            growth >= lineHeight * (FOUR_LINE_TEXT.count { line -> line == '\n' } - 1),
        )
    }

    // What:     `@Test fun theErrorCardHoldsItsTimeWhileItsDismissControlHasTheKeyboard()` focuses the error's dismiss
    //           control with Tab.
    // Why:      A message that holds the keyboard must not go from under the keyboard, as the shared overlay keeps an
    //           error card too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the error card holds its time while its dismiss control has the keyboard", () => {
    //   render(host); show(error); await user.tab(); expect(queue.nextExpiryMs()).toBeNull();
    // });
    // ```
    /** Confirms keyboard focus on the error card's dismiss control stops its visible time. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theErrorCardHoldsItsTimeWhileItsDismissControlHasTheKeyboard() {
        showHost()
        showMessage(feedbackFolderOpenFailed())
        composeTestRule.runOnIdle { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** How many nodes on screen can be asked to take focus, which bounds one round of Tab. */
        val targets: Int = composeTestRule
            .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.RequestFocus))
            .fetchSemanticsNodes()
            .size
        /** Tab presses made so far. */
        var presses = 0
        while (presses < targets && !hasFocusedDismiss(FeedbackKind.ERROR)) {
            pressTab()
            presses += 1
        }
        assertTrue("Tab reaches the error's dismiss control", hasFocusedDismiss(FeedbackKind.ERROR))
        assertNull(
            "an error card whose dismiss control holds the keyboard schedules no expiry",
            feedback.queue.nextExpiryMs(),
        )
    }
}
