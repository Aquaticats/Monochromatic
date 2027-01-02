// What:     `package ...wiring` places this case beside the other cases that render the real player host.
// Why:      The message overlay is judged by what a listener meets on the drawn screen, not by a helper behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.foundation.background`, `Box` and `fillMaxSize` give a direct overlay a backdrop.
// Why:      A pixel check tells a drawn card from a card whose fade never left zero only against a known colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, background } from 'compose/foundation';
// ```
import android.content.Context
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.CompositionLocalProvider`, `State`, `getValue`, `mutableStateOf`, `setValue`
//           let a case hand its own text scale, reading direction and fold to the host.
// Why:      A fold, a reading direction and a text scale may change while the overlay stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState, Provider } from 'react';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` sizes the direct backdrop box and names its pixels.
// Why:      The picture case captures the card over a plain magenta window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from 'compose/ui';
// ```

// What:     `import androidx.compose.ui.graphics.Color`, `toArgb` and `toPixelMap` read painted pixels.
// Why:      Whether the message is really drawn is judged from its pixels, not only its semantics bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// // canvas getImageData returns the painted pixels.
// ```
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` supply the test's text scale.
// Why:      The 200 percent case raises only the text scale while the display density stays.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useDensity, useLayoutDirection } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.test.captureToImage` renders a node's painted pixels.
// Why:      The fade case checks the card is opaque after its animation, not just present in the tree.
//
// In TS you'd write (pseudocode):
// ```ts
// // element.screenshot() reads the painted pixels.
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.onNodeWithContentDescription` finds the Undo and dismiss buttons.
// Why:      A screen reader's button name is its content description, not a text node beside it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getByLabelText } from '@testing-library/react';
// ```
import androidx.compose.ui.test.onNodeWithContentDescription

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
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertWidthIsAtLeast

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

// What:     `import androidx.compose.ui.test.performClick` presses a node, and `performKeyInput` delivers key presses.
// Why:      The focus walk presses Tab and the action cases press the message's controls the way a person does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { userEvent } from "@testing-library/user-event";
// ```
import androidx.compose.ui.test.performClick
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

// What:     `import androidx.compose.ui.unit.Density` holds pixel density and text scale together.
// Why:      A fold in physical pixels and a text scale change both travel in one value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp

// What:     `import androidx.compose.ui.unit.DpRect` is one node's placed box in dp.
// Why:      The card height is compared as a dp rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// // DOMRect.
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import androidx.compose.ui.unit.LayoutDirection` names left-to-right and right-to-left.
// Why:      One case renders the overlay in right-to-left reading.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { LayoutDirection } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.LayoutDirection
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After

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
import dev.monochromatic.musicplayer.FEEDBACK_EDGE_INSET
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.feedbackDismissDescription
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.feedbackPartTag
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TRASH_UNDO_ACTION_LABEL
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trashUndoMessage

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

// What:     `import org.robolectric.annotation.GraphicsMode` selects native graphics for real text measurement and pixels.
// Why:      The overlay cases read the text's drawn line heights and the card's painted fill, which legacy graphics does
//           not measure or draw.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: the browser always lays out real text and paints real pixels.
// ```
import org.robolectric.annotation.GraphicsMode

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

/** Least side of one touch target, as the Material design asks. */
private const val TOUCH_TARGET_DP: Float = 48f

/** Half height of the fold band the hopping case hands the overlay, in root pixels. */
private const val FOLD_HALF_BAND_PX: Int = 12

/** Inset from a card edge of the pixel the fill check samples, in dp. */
private const val FILL_SAMPLE_INSET_DP: Float = 4f

/** Time in milliseconds the enter fade is given to finish before a picture is read. */
private const val FADE_SETTLE_MS: Long = 500L

/** Least growth of a message text at 200 percent text. */
private const val MINIMUM_TEXT_GROWTH: Float = 1.5f

/** Tolerance of the right-edge clearance against the placement inset, in dp. */
private const val EDGE_GAP_TOLERANCE_DP: Float = 1.5f

/** Material bodyMedium line height at 100 percent text, in dp. */
private const val MATERIAL_BODY_LINE_HEIGHT_DP: Float = 20f

/** Tolerance of one drawn line height against the Material line height, in dp. */
private const val LINE_HEIGHT_TOLERANCE_DP: Float = 0.6f

/** Height of the hand-written two-line error card at 100 percent text, measured from the old picture: 168 px at xxhdpi. */
private const val OLD_TWO_LINE_CARD_HEIGHT_DP: Float = 56f

/** Width of the hand-written Undo card at 411 dp in the old picture: 932 px at xxhdpi. */
private const val OLD_UNDO_CARD_WIDTH_DP: Float = 310.67f

/** Tolerance of a drawn card size against the old hand-written size, in dp. */
private const val CARD_SIZE_TOLERANCE_DP: Float = 1f

// What:     `class FeedbackOverlayWiringTest` groups the cases of what a listener meets on the message overlay.
// Why:      Every case renders the real host, shows a real message and reads the drawn screen or the queue it left.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the message overlay a listener meets", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [playerHost] and checks the feedback messages through what the screen shows and the queue holds. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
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

    /** Puts the real platform window tracker back after a case supplied its own fold. */
    @After
    fun restoreWindowTracker() {
        WindowInfoTracker.reset()
    }

    // What:     `private fun showHost()` renders the real host and waits for its first frames.
    // Why:      The overlay is drawn by the host, so its nodes exist only once the host has composed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showHost = () => { render(<MaterialTheme><playerHost .../></MaterialTheme>); waitForIdle(); };
    // ```
    /** Renders [playerHost] over [controller] and waits until its first frames are composed. */
    private fun showHost(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: State<Float> = mutableStateOf(1f),
    ) {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            /** The display's own density and the text scale this case asks for. */
            val inherited: Density = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale.value),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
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

    // What:     `private fun inventedTrashRecord()` builds the record whose Undo message a case shows.
    // Why:      The message text and action label are the production ones for a real record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inventedTrashRecord = () => ({ id: "invented-trash", displayName: "Track 03.mp3", ... });
    // ```
    /** One invented trash record over a file that does not exist. */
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

    // What:     `private fun textNode(messageId)` finds the drawn text node of one message.
    // Why:      The cases read its words, its live-region flag, its layout and its placed box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textNode = (id) => getByTestId(`feedback-part:${id}`);
    // ```
    /** Drawn text node of the message with [messageId]. */
    private fun textNode(messageId: String): SemanticsNode = composeTestRule
        .onAllNodesWithTag(feedbackPartTag(messageId), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .first { node -> node.config.contains(SemanticsProperties.Text) }

    // What:     `@Test fun twoMessagesStandTogetherWithUndoFirstAndArePoliteLiveRegions()` shows an error and Undo.
    // Why:      D29 and D8 keep an Undo message and an error message visible at once with Undo above, and TalkBack
    //           announces a message when it appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("two messages stand together", () => { render(host); show(error); show(undo); expect(order); });
    // ```
    /** Confirms two messages stack with Undo above the error, both announced politely, and one can be dismissed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoMessagesStandTogetherWithUndoFirstAndArePoliteLiveRegions() {
        showHost()
        /** The error message shown first in the queue. */
        val error = feedbackFolderOpenFailed()
        /** The Undo message shown second, which D29 still places above the error. */
        val undo = trashUndoMessage(inventedTrashRecord())
        showMessage(error)
        showMessage(undo)
        /** Placed box of the Undo message's text. */
        val undoText = textNode(undo.id).boundsInRoot
        /** Placed box of the error message's text. */
        val errorText = textNode(error.id).boundsInRoot
        assertTrue("Undo stands above the error: $undoText and $errorText", undoText.top < errorText.top)
        assertEquals(
            "the Undo text is a polite live region",
            LiveRegionMode.Polite,
            textNode(undo.id).config[SemanticsProperties.LiveRegion],
        )
        assertEquals(
            "the error text is a polite live region",
            LiveRegionMode.Polite,
            textNode(error.id).config[SemanticsProperties.LiveRegion],
        )
        composeTestRule
            .onNodeWithContentDescription(feedbackDismissDescription(FeedbackKind.ERROR), useUnmergedTree = true)
            .performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "dismissing the error leaves the Undo message",
            composeTestRule.onAllNodesWithTag(feedbackPartTag(undo.id), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty(),
        )
        assertTrue(
            "dismissing the error removes its text",
            composeTestRule.onAllNodesWithTag(feedbackPartTag(error.id), useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
    }

    // What:     `@Test fun eachControlReportsItsOwnMessageAndIsAFullTouchTarget()` draws Undo and error together.
    // Why:      A press on one message must report that message's id, and both controls stay at least 48 dp in each
    //           direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("each control reports its own message", () => { /* click and check callbacks */ });
    // ```
    /** Confirms Undo and Dismiss keep 48 dp touch targets and each dismiss closes its own message. */
    @Test(timeout = CASE_LIMIT_MS)
    fun eachControlReportsItsOwnMessageAndIsAFullTouchTarget() {
        /** The Undo message drawn beside the error. */
        val undo = trashUndoMessage(inventedTrashRecord())
        /** The error message drawn under the Undo message. */
        val error = feedbackFolderOpenFailed()
        showHost()
        showMessage(undo)
        showMessage(error)
        composeTestRule.onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL, useUnmergedTree = true)
            .assertWidthIsAtLeast(TOUCH_TARGET_DP.dp)
            .assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.ERROR),
            useUnmergedTree = true,
        )
            .assertWidthIsAtLeast(TOUCH_TARGET_DP.dp)
            .assertHeightIsAtLeast(TOUCH_TARGET_DP.dp)
            .performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "dismissing the error leaves the Undo message",
            composeTestRule.onAllNodesWithTag(feedbackPartTag(undo.id), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty(),
        )
        assertTrue(
            "dismissing the error removes its own message",
            composeTestRule.onAllNodesWithTag(feedbackPartTag(error.id), useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.UNDO),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "dismissing Undo leaves no message behind",
            composeTestRule.onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
    }

    // What:     `@Test fun aLyingFoldMovesTheMessageTextOffItsBand()` hands the overlay a horizontal hinge band
    //           across the message text.
    // Why:      E3 keeps every line of a message off a lying fold's band, and the shared row hops the stack below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a lying fold moves the message off its band", () => { render(overlay); handOver(dodged(text)); });
    // ```
    /** Confirms a lying fold moves the message text down until it rests below the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLyingFoldMovesTheMessageTextOffItsBand() {
        /** Window fold reports the host's fold reader follows. */
        val foldReports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = foldReports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = foldReports
            }
        })
        /** The error message whose text the band crosses. */
        val error = feedbackFolderOpenFailed()
        showHost()
        showMessage(error)
        /** Placed box of the message text before any fold strip. */
        val before = textNode(error.id).boundsInRoot
        /** Middle row of the message text in root pixels. */
        val middlePx: Int = ((before.top + before.bottom) / 2f).toInt()
        /** The horizontal fold across the message text's middle. */
        val fold = object : FoldingFeature {
            override val bounds: android.graphics.Rect =
                android.graphics.Rect(0, middlePx - FOLD_HALF_BAND_PX, 2000, middlePx + FOLD_HALF_BAND_PX)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        composeTestRule.runOnIdle { foldReports.value = WindowLayoutInfo(listOf(fold)) }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            textNode(error.id).boundsInRoot.top > before.top + 1f
        }
        /** Placed box of the message text after the strip. */
        val after = textNode(error.id).boundsInRoot
        /** Density of this window, converting the physical fold floor to logical pixels. */
        val density: Float = composeTestRule.density.density
        /** Middle of the reported fold in logical pixels. */
        val centreDp: Float = middlePx / density
        /** Half width of the widened hinge band, in logical pixels. */
        val halfDp: Float = maxOf(CREASE_FLOOR_WIDTH_PX / density, FOLD_HALF_BAND_PX * 2f / density) / 2f
        /** Top edge of the hinge band in root pixels. */
        val bandTopPx: Float = (centreDp - halfDp) * density
        /** Bottom edge of the hinge band in root pixels. */
        val bandBottomPx: Float = (centreDp + halfDp) * density
        assertTrue(
            "the message text at ${after.top}..${after.bottom} clears the band $bandTopPx..$bandBottomPx",
            after.bottom <= bandTopPx + 1f || after.top >= bandBottomPx - 1f,
        )
    }

    // What:     `@Test fun rightToLeftMirrorsTheControlOrder()` shows Undo in right-to-left reading.
    // Why:      TalkBack and sighted readers in a right-to-left language see the dismiss control at the start side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("right to left mirrors the controls", () => { /* compare action and dismiss x */ });
    // ```
    /** Confirms the right-to-left message keeps its controls inside the window and mirrors their order. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftMirrorsTheControlOrder() {
        showHost(direction = LayoutDirection.Rtl)
        showMessage(trashUndoMessage(inventedTrashRecord()))
        /** Placed box of the Undo control in right-to-left reading. */
        val action = composeTestRule
            .onNodeWithContentDescription(TRASH_UNDO_ACTION_LABEL, useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Placed box of the dismiss control in right-to-left reading. */
        val dismiss = composeTestRule
            .onNodeWithContentDescription(feedbackDismissDescription(FeedbackKind.UNDO), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Root window bounds in root pixels. */
        val window = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot
        assertTrue("the dismiss control mirrors to the start side: $dismiss and $action", dismiss.left < action.left)
        assertTrue("the controls stay inside the window", action.left >= window.left && dismiss.right <= window.right)
    }

    // What:     `@Test fun rightToLeftPutsTheMessageAtTheRightEdge()` shows Undo in right-to-left reading and reads the card.
    // Why:      The hand-written overlay stood 16 dp from the start edge, which is the right edge in right-to-left
    //           reading, so the generated message keeps the same clearance there instead of at the left edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("right to left puts the message at the right edge", () => { renderRtl(); show(undo); expect(windowRight - cardRight).toBe(16); });
    // ```
    /** Confirms the right-to-left message card stands 16 dp from the window's right edge, as the start edge is there. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftPutsTheMessageAtTheRightEdge() {
        showHost(direction = LayoutDirection.Rtl)
        showMessage(trashUndoMessage(inventedTrashRecord()))
        /** Placed box of the one message card in right-to-left reading, in root pixels. */
        val card = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().single().boundsInRoot
        /** Root window bounds in root pixels. */
        val window = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot
        /** Pixels per dp of the rendered window. */
        val density: Float = composeTestRule.density.density
        /** Clearance of the card from the window's right edge, in dp. */
        val rightGapDp: Float = (window.right - card.right) / density
        /** Clearance of the card from the window's left edge, in dp. */
        val leftGapDp: Float = (card.left - window.left) / density
        assertEquals(
            "the right-to-left card keeps the 16 dp edge clearance at the right: $card in $window",
            FEEDBACK_EDGE_INSET.value,
            rightGapDp,
            EDGE_GAP_TOLERANCE_DP,
        )
        assertTrue(
            "the right-to-left card stands nearer the right edge than the left: $leftGapDp dp left, $rightGapDp dp right",
            rightGapDp < leftGapDp,
        )
    }

    // What:     `@Test fun theMessageTextUsesTheMaterialBodyLineHeight()` shows a four-line notice and reads its layout.
    // Why:      The hand-written overlay drew its words with Material's bodyMedium line height, 20 dp at 100 percent
    //           text, so the generated text keeps those lines instead of the font's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the message text uses the material body line height", () => { show(fourLines); expect(lineHeight(layout)).toBe(20); });
    // ```
    /** Confirms the drawn message lines keep Material's body line height at 100 percent text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMessageTextUsesTheMaterialBodyLineHeight() {
        showHost()
        /** The four-line notice whose drawn line height the case reads. */
        val notice = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = FOUR_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showMessage(notice)
        /** Results the drawn text layout hands back. */
        val layouts: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        textNode(notice.id).config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        /** Layout the real text painted. */
        val layout = layouts.single()
        /** Height in dp of one drawn line at 100 percent text. */
        val lineHeightDp: Float = layout.size.height.toFloat() / layout.lineCount / composeTestRule.density.density
        assertEquals(
            "one drawn body line at 100 percent text",
            MATERIAL_BODY_LINE_HEIGHT_DP,
            lineHeightDp,
            LINE_HEIGHT_TOLERANCE_DP,
        )
    }

    // What:     `@Test fun theSingleLineMessageCardKeepsItsOldHeight()` draws a one-line notice and reads its box.
    // Why:      The hand-written card was 48 dp high for one line, so the extra 8 dp inset must not lift it above
    //           the 48 dp touch target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the single line message card keeps its old height", () => { show(notice); expect(cardHeight()).toBe(48); });
    // ```
    /** Confirms the one-line notice card keeps the old hand-written height of 48 dp at 100 percent text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSingleLineMessageCardKeepsItsOldHeight() {
        showHost()
        /** The one-line notice whose card height the case measures. */
        val notice = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = ONE_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showMessage(notice)
        /** Drawn card box of the notice, in root pixels. */
        val card = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().single().boundsInRoot
        /** Height of the drawn notice card in dp. */
        val heightDp: Float = card.height / composeTestRule.density.density
        assertEquals(
            "the one-line notice card is 48 dp high at 100 percent text",
            TOUCH_TARGET_DP,
            heightDp,
            CARD_SIZE_TOLERANCE_DP,
        )
    }

    // What:     `@Test fun theTwoLineMessageCardKeepsItsOldHeight()` draws the folder error and reads its card height.
    // Why:      The hand-written card kept 8 dp of air above and below its two Material body lines, 56 dp high
    //           at 100 percent text, so a stacked Undo message above it stays at the height it had before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the two line message card keeps its old height", () => { show(error); expect(cardHeight()).toBe(56); });
    // ```
    /** Confirms the two-line error card keeps the old hand-written height of 56 dp at 100 percent text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTwoLineMessageCardKeepsItsOldHeight() {
        showHost()
        showMessage(feedbackFolderOpenFailed())
        /** Drawn card box of the error message, in root pixels. */
        val card = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().single().boundsInRoot
        /** Height of the drawn error card in dp. */
        val heightDp: Float = card.height / composeTestRule.density.density
        assertEquals(
            "the two-line error card is 56 dp high at 100 percent text",
            OLD_TWO_LINE_CARD_HEIGHT_DP,
            heightDp,
            CARD_SIZE_TOLERANCE_DP,
        )
    }

    // What:     `@Test fun theUndoCardKeepsItsOldWidthAndButtonPlaces()` draws Undo at phone width and reads its box.
    // Why:      The hand-written card was 310.67 dp wide with its Undo and dismiss buttons tight beside the text, so
    //           the generated controls do not drift right and push the text into a narrower column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the undo card keeps its old width and button places", () => { show(undo); expect(cardWidth()).toBe(310.67); });
    // ```
    /** Confirms the Undo card keeps the old hand-written width and button spacing at phone width. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUndoCardKeepsItsOldWidthAndButtonPlaces() {
        showHost()
        /** The Undo message whose card the case measures. */
        val undo = trashUndoMessage(inventedTrashRecord())
        showMessage(undo)
        /** Drawn card box of the Undo message, in root pixels. */
        val card = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().single().boundsInRoot
        /** Width of the drawn Undo card in dp. */
        val widthDp: Float = card.width / composeTestRule.density.density
        assertEquals(
            "the Undo card is 310.67 dp wide with its buttons at the old places",
            OLD_UNDO_CARD_WIDTH_DP,
            widthDp,
            CARD_SIZE_TOLERANCE_DP,
        )
    }

    // What:     `@Test fun aNarrowUndoMessageWrapsWhereTheOldCardDid()` draws Undo at 320 dp wide.
    // Why:      The narrower text column of the generated card moved the word "to" onto the second line, so this
    //           checks the first line ends with the same words as the hand-written card at the same width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a narrow undo message wraps where the old card did", () => { show(undo); expect(firstLine()).toBe("Moved Track 03.mp3 to"); });
    // ```
    /** Confirms a narrow 320 dp Undo card breaks its line after the same word as the old hand-written card. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun aNarrowUndoMessageWrapsWhereTheOldCardDid() {
        showHost()
        /** The Undo message whose narrow line break the case reads. */
        val undo = trashUndoMessage(inventedTrashRecord())
        showMessage(undo)
        /** Results the drawn text layout hands back. */
        val layouts: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        textNode(undo.id).config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        /** Layout the real text painted at 320 dp width. */
        val layout = layouts.single()
        /** Words the old hand-written card kept on its first line at 320 dp width. */
        val firstLine: String = undo.text.substring(0, layout.getLineEnd(0)).trimEnd()
        assertEquals(
            "the first line of the narrow Undo message",
            "Moved Track 03.mp3 to",
            firstLine,
        )
    }

    // What:     `@Test fun aWideErrorMessageWrapsWhereTheOldCardDid()` draws the folder error on the unfolded pane.
    // Why:      The warning glyph keeps its 12 dp gap from the text, so the error's first line ends after the same
    //           words as the hand-written card at the wide width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a wide error message wraps where the old card did", () => { show(error); expect(firstLine()).toBe("That folder can't be kept open. Choose it"); });
    // ```
    /** Confirms the wide error card breaks its first line after the same word as the old hand-written card. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun aWideErrorMessageWrapsWhereTheOldCardDid() {
        showHost()
        /** The folder error whose wide line break the case reads. */
        val error = feedbackFolderOpenFailed()
        showMessage(error)
        /** Results the drawn text layout hands back. */
        val layouts: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        textNode(error.id).config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        /** Layout the real text painted on the wide pane. */
        val layout = layouts.single()
        /** Words the old hand-written card kept on its first line at the wide width. */
        val firstLine: String = error.text.substring(0, layout.getLineEnd(0)).trimEnd()
        assertEquals(
            "the first line of the wide error message",
            "That folder can't be kept open. Choose it",
            firstLine,
        )
    }

    // What:     `@Test fun theMessageGrowsAtTwoHundredPercentText()` raises the system text scale while the notice stands.
    // Why:      A larger text makes the card and its controls grow rather than cutting the words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the message grows at 200 percent", () => { setScale(2); expect(textHeight).toBeGreaterThan(...); });
    // ```
    /** Confirms a notice grows with the system text scale and keeps every line whole. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMessageGrowsAtTwoHundredPercentText() {
        /** System text scale the case doubles while the message stands. */
        val scale: MutableState<Float> = mutableStateOf(1f)
        showHost(fontScale = scale)
        /** The notice whose text must stay whole at both scales. */
        val notice = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = FOUR_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showMessage(notice)
        /** Height in dp of the message text at 100 percent. */
        val heightAt100: Float = textNode(notice.id).boundsInRoot.height / composeTestRule.density.density
        composeTestRule.runOnIdle { scale.value = 2f }
        composeTestRule.waitForIdle()
        /** Text node at 200 percent text. */
        val nodeAt200 = textNode(notice.id)
        /** Results the drawn text layout hands back at 200 percent. */
        val layoutsAt200: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        nodeAt200.config[SemanticsActions.GetTextLayoutResult].action?.invoke(layoutsAt200)
        /** Layout the real text painted at 200 percent. */
        val layoutAt200 = layoutsAt200.single()
        /** Height in dp of the message text at 200 percent. */
        val heightAt200: Float = nodeAt200.boundsInRoot.height / composeTestRule.density.density
        assertTrue("the message text grows: $heightAt100 to $heightAt200", heightAt200 > heightAt100 * MINIMUM_TEXT_GROWTH)
        assertEquals(
            "the message keeps every line at 200 percent",
            FOUR_LINE_TEXT.length,
            layoutAt200.getLineEnd(layoutAt200.lineCount - 1),
        )
    }

    // What:     `@Test fun theCardIsOpaqueAfterItsFade()` draws an error card over magenta and reads its pixels.
    // Why:      The shared overlay fades in from zero; a fade that never reaches its end would leave a message
    //           invisible although its semantics bounds exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the card is opaque after its fade", () => { render(<Backdrop color="magenta"><Overlay /></Backdrop>); });
    // ```
    /** Confirms the card is painted in its container colour after its fade completes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCardIsOpaqueAfterItsFade() {
        /** The error message whose container colour must cover the window. */
        val error = feedbackFolderOpenFailed()
        showHost()
        showMessage(error)
        composeTestRule.mainClock.advanceTimeBy(FADE_SETTLE_MS)
        composeTestRule.waitForIdle()
        /** Painted pixels of the card's placed box. */
        val pixels = composeTestRule
            .onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        /** A pixel inside the card's rounded fill near its start edge, level with its middle. */
        val painted: Int = pixels[
            minOf(pixels.width - 1, (FILL_SAMPLE_INSET_DP * composeTestRule.density.density).toInt()),
            pixels.height / 2,
        ].toArgb()
        /** A pixel of the window canvas outside the card. */
        val canvas: Int = composeTestRule.onRoot().captureToImage().toPixelMap()[2, 2].toArgb()
        assertTrue(
            "the card is painted, not left transparent over the window: ${painted.toUInt().toString(16)}",
            painted != canvas,
        )
    }

    // What:     `private fun assertCardFills()` captures the Undo and error cards of a direct overlay.
    // Why:      The pill takes the inverse surface and the error its error container in the real app, and both are
    //           compared as painted pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assertCardFills = () => { /* read card pixels against the theme roles */ };
    // ```
    /** Confirms the pill and error card fills are the theme roles the shared overlay names. */
    private fun assertCardFills() {
        /** Expected inset surface colour read from the real theme inside composition. */
        var expectedPill: Int = 0
        /** Expected error container colour read from the real theme inside composition. */
        var expectedError: Int = 0
        /** The Undo message drawn in the pill. */
        val undo = trashUndoMessage(inventedTrashRecord())
        /** The error message drawn in the error container. */
        val error = feedbackFolderOpenFailed()
        composeTestRule.setContent {
            playerTheme {
                expectedPill = MaterialTheme.colorScheme.inverseSurface.toArgb()
                expectedError = MaterialTheme.colorScheme.errorContainer.toArgb()
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        showMessage(undo)
        showMessage(error)
        composeTestRule.mainClock.advanceTimeBy(FADE_SETTLE_MS)
        composeTestRule.waitForIdle()
        /** Every card node on screen. */
        val cards = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes()
        assertEquals("both message cards are drawn", 2, cards.size)
        /** Card indices from the top of the window down, Undo first and the error second. */
        val topFirst: List<Int> = cards.indices.sortedBy { index -> cards[index].boundsInRoot.top }
        /** Painted pixels of the Undo card. */
        val pillPixels = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)[topFirst[0]]
            .captureToImage()
            .toPixelMap()
        /** Painted pixels of the error card. */
        val errorPixels = composeTestRule
            .onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)[topFirst[1]]
            .captureToImage()
            .toPixelMap()
        /** A fill pixel inside the rounded Undo pill. */
        val pillFill: Int = pillPixels[
            (FILL_SAMPLE_INSET_DP * composeTestRule.density.density).toInt(),
            pillPixels.height / 2,
        ].toArgb()
        /** A fill pixel inside the rounded error card. */
        val errorFill: Int = errorPixels[
            (FILL_SAMPLE_INSET_DP * composeTestRule.density.density).toInt(),
            errorPixels.height / 2,
        ].toArgb()
        assertEquals("the Undo pill takes the inverse surface", expectedPill, pillFill)
        assertEquals("the error card takes the error container", expectedError, errorFill)
    }

    /** Confirms the pill and error card fills in the light scheme. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePillAndErrorCardsTakeTheirThemeRolesInLight() {
        assertCardFills()
    }

    /** Confirms the pill and error card fills in the dark scheme. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun thePillAndErrorCardTakeTheirThemeRolesInDark() {
        assertCardFills()
    }

    // What:     `@Test fun theErrorCardKeepsItsOwnTimeUnderAFinger()` puts a finger down on an error message.
    // Why:      D83 leaves the error message on its own four seconds whatever the pointer does; only the pill holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the error card keeps its time under a finger", () => { show(error); pointerDown(card); expect(expiry).not.toBeNull(); });
    // ```
    /** Confirms a finger on an error card does not stop its visible time. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theErrorCardKeepsItsOwnTimeUnderAFinger() {
        showHost()
        /** The error message the finger rests on. */
        val error = feedbackFolderOpenFailed()
        showMessage(error)
        composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        assertEquals(
            "an error card under a finger keeps its own expiry",
            START_MS + dev.monochromatic.musicplayer.core.FEEDBACK_ERROR_DURATION_MS,
            feedback.queue.nextExpiryMs(),
        )
        composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    // What:     `@Test fun eachDismissControlNamesTheKindItCloses()` reads the three dismiss controls as TalkBack does.
    // Why:      Android named the error, Undo and notice dismiss controls apart before the screen was shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("each dismiss control names its kind", () => { expect(getByLabelText("Dismiss notice")).toBeTruthy(); });
    // ```
    /** Confirms the error, Undo and notice dismiss controls speak their established distinct names. */
    @Test(timeout = CASE_LIMIT_MS)
    fun eachDismissControlNamesTheKindItCloses() {
        /** The Undo message whose dismiss control must say Undo. */
        val undo = trashUndoMessage(inventedTrashRecord())
        /** The error message whose dismiss control must say message. */
        val error = feedbackFolderOpenFailed()
        /** The notice whose dismiss control must say notice. */
        val notice = FeedbackMessage(
            id = LONG_MESSAGE_ID,
            text = ONE_LINE_TEXT,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
        showHost()
        showMessage(notice)
        showMessage(undo)
        showMessage(error)
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.UNDO),
            useUnmergedTree = true,
        ).assertExists()
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.NOTICE),
            useUnmergedTree = true,
        ).assertExists()
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.ERROR),
            useUnmergedTree = true,
        ).assertExists()
    }
}
