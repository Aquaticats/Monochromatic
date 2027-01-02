// Placement cases of the feedback overlay, rendered for real under Robolectric over the player host: the messages
// float 16dp above the transport deck's top edge at two deck heights and keep the page's bottom edge where no deck is
// drawn, and the deck, the track list and the folder browser keep their bounds while one shows.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `playerHost`, `PlayerController` and the feedback queue of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` types the application context the host reads its saved templates through.
// Why:      Robolectric keeps the app's process state across the cases of a run, so each case starts from a known one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.compose.foundation.layout.Box` stacks the overlay over the page in these cases.
// Why:      The crease case renders the overlay's own container, which needs a box to align itself in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.fillMaxSize` gives that box the whole window.
// Why:      The crease rule is half the window wide, so the box must be the window the case measures against.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.ui.Modifier` sizes that box.
// Why:      The case draws the box with one modifier chain.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.material3.MaterialTheme` wraps the host in the theme the app draws with.
// Why:      A host rendered outside a theme reads no color roles, so its composables would draw default colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.CompositionLocalProvider` overrides a value for every composable inside
//           it, such as the display's text scale.
// Why:      The deck takes its height from the text size, so a case that needs a taller deck hands the host a larger
//           text scale here instead of rendering the whole class at another device qualifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Provider } from "compose/runtime";
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.test.hasTestTag` finds the node a test tag names.
// Why:      The deck, the list and the message are located by their tags rather than by their text, so no wording
//           change can break these cases.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasTestTag } from "compose/ui/test";
// ```
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.click
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.hasTestTag

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` gives each case an empty activity to render in.
// Why:      The wiring cases render the real host in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "compose/ui/test/junit4";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithContentDescription` finds the dismiss control by what it speaks.
// Why:      The case dismisses the message through the control the user presses, not through the queue.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithContentDescription } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onNodeWithContentDescription

// What:     `import androidx.compose.ui.test.performClick` presses the node it is called on.
// Why:      Dismissing the message is a press on its control, which is the path the user takes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performClick } from "compose/ui/test";
// ```
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.test.onRoot` measures the window the cases draw in.
// Why:      The crease case compares the message's right edge with half of the window's width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.test.getUnclippedBoundsInRoot` reports where a node was placed.
// Why:      The cases compare the message's bottom edge with the deck's top edge, and the deck's and the list's own
//           bounds before and after a message.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getUnclippedBoundsInRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the display's pixel density and text scale from
//           inside composition.
// Why:      The taller-deck case raises only the text scale, and it keeps the display's own pixel density so the dp it
//           measures are the dp the other cases measure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useDensity } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.unit.Density` is the pair of numbers that converts physical pixels to dp and
//           that scales text.
// Why:      A taller deck comes from a larger text scale at the same pixel density, which one Density value states.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.Dp` is the type of the bounds the cases compare.
// Why:      Compose reports bounds in dp, so the assertions work in the same unit as the design sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp

// What:     `import androidx.compose.ui.unit.DpRect` is one node's placed box in dp.
// Why:      The cases hold a deck's and a list's bounds from before a message and compare them with the bounds after.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DpRect } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import androidx.test.core.app.ApplicationProvider` gives the app's context to the store calls below.
// Why:      The template, auto-play and sweep state are stored process-wide, so the cases reset them through a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, the queue and the tags the cases read.
// Why:      The cases render the production host, so they name its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, SessionStore, Track } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_DECK_GAP
import dev.monochromatic.musicplayer.FEEDBACK_EDGE_INSET
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FEEDBACK_OVERLAY_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.PaneClearance
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.rightPaneClearance
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.feedbackDismissDescription
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost

// What:     `import org.junit.*` brings in the assertions, the per-case setup and the test annotations.
// Why:      Each case renders once, acts once and compares the bounds it read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, beforeEach, test } from "test";
// ```
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `private const val COVER_BOUND_SLACK_DP: Float = 0.5f` is the tolerance of a bounds comparison.
// Why:      The layout rounds a dp distance to whole pixels for the display's density, so a measured edge can sit a
//           fraction of a dp away from the design value.
//
// In TS you'd write (pseudocode):
// ```ts
// const COVER_BOUND_SLACK_DP = 0.5;
// ```
private const val COVER_BOUND_SLACK_DP: Float = 0.5f

// What:     `private const val EXTENSION_TEMPLATE: String` makes every track row show its file extension.
// Why:      The host builds its rows from the saved template, so a case that leaves another template behind would
//           measure different rows.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXTENSION_TEMPLATE = "$mi(ext)$";
// ```
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

// What:     `private const val LARGE_TEXT_SCALE: Float = 1.5f` is the text scale the phone's deck is drawn at in
//           `PhoneBarsWiringTest`, which is where the deck stacks its transport row and its mode control.
// Why:      The deck takes its height from the text it draws, so this is the scale that makes the deck taller than the
//           cover case's deck without changing the window's width or its pixel density.
//
// In TS you'd write (pseudocode):
// ```ts
// const LARGE_TEXT_SCALE = 1.5;
// ```
private const val LARGE_TEXT_SCALE: Float = 1.5f

// What:     `class FeedbackOverlayPlacementWiringTest` groups the cases of where the feedback overlay is drawn.
// Why:      The overlay's distance above the deck comes from the deck's measured layout, which no pure function can
//           answer, so each case pins it through what the real host places.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("feedback overlay placement", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [playerHost] on the folded cover and asserts where the feedback overlay floats. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
class FeedbackOverlayPlacementWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine, so no native library or audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], which owns the library the host draws. */
    private val controller = PlayerController(engine)

    /** Feedback queue the host draws and this test fills with one message. */
    private val feedback = FeedbackHostState()

    // What:     `@Before fun resetProcessState()` puts the process-wide state of the app into a known shape.
    // Why:      Robolectric keeps the app's classes loaded across the cases of a run, so the template cache and the
    //           sweep progress carry over; each case starts from a template that shows every file extension and from an
    //           idle sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beforeEach(() => { saveTemplate(TRACK_ROWS, EXTENSION_TEMPLATE); saveAutoPlayOnSelect(false); reset(); });
    // ```
    /** Saves the extension template for the track rows and clears the sweep progress. */
    @Before
    fun resetProcessState() {
        /** Application context that the host reads the saved templates through. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /**
     * Shows the real host over [controller] on the folded cover and waits until its first frames are composed.
     *
     * @param fontScale text scale the host draws with, or null to keep the scale the test display reports
     */
    private fun showHost(fontScale: Float? = null) {
        composeTestRule.setContent {
            MaterialTheme {
                // What:     `LocalDensity provides Density(...)` hands every composable below the display's pixel density
                //           at the text scale the case asked for, which is the display's own unless a case passes one.
                // Why:      The deck's height follows the text scale, so this is how a case renders a taller deck while
                //           the width and the density stay those of the class qualifier (D29).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <Density.Provider value={{ density, fontScale: fontScale ?? inherited.fontScale }}>{host}</Density.Provider>
                // ```
                CompositionLocalProvider(
                    LocalDensity provides Density(
                        density = LocalDensity.current.density,
                        fontScale = fontScale ?: LocalDensity.current.fontScale,
                    ),
                ) {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Shows one Undo message through the queue the host reads, and waits for the frame it appears in. */
    private fun showTrashUndo() {
        composeTestRule.runOnIdle { feedback.showFeedback(trashUndoMessage(inventedTrashRecord())) }
        composeTestRule.waitForIdle()
    }

    // What:     `private fun inventedTrashRecord()` builds the record whose Undo message the case shows.
    // Why:      The message text is then the production text for a real record, never a hand-written stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inventedTrashRecord = () => ({ id: "invented-trash", displayName: "Track 03.mp3", ... });
    // ```
    /** One invented trash record over the fourth invented track, with no cache copy and no file behind it. */
    private fun inventedTrashRecord(): TrashRecord = TrashRecord(
        id = "invented-trash",
        displayName = "${titleOf(3)}.mp3",
        route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
        trackUri = "content://invented/alpha/3",
        treeUri = null,
        parentDocumentId = null,
        mimeType = "audio/mpeg",
        copyPath = null,
        sizeBytes = 0L,
    )

    /** Bounds of the node a test tag names, read from the unmerged tree where the tags sit. */
    private fun boundsOf(tag: String): DpRect =
        composeTestRule.onNode(hasTestTag(tag), useUnmergedTree = true).getUnclippedBoundsInRoot()

    /** Bounds of the first placed node that matches [matcher]. */
    private fun placedBounds(matcher: androidx.compose.ui.test.SemanticsMatcher): DpRect =
        (composeTestRule.firstOnScreen(matcher)
            ?: error("no placed node matches $matcher")).getUnclippedBoundsInRoot()

    /** The player panel's bounds in the frame on screen. */
    private fun deckBounds(): DpRect = placedBounds(hasOneTagOf(DECK_TAGS))

    /** The folder names area's bounds in the frame on screen. */
    private fun folderPickerBounds(): DpRect = placedBounds(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Puts the real platform window tracker back after a case supplied its own fold. */
    @After
    fun restoreWindowTracker() {
        WindowInfoTracker.reset()
    }

    // What:     `private fun assertBoundsEqual(what, before, after)` compares one node's box before and after a show.
    // Why:      D83 forbids a message from resizing the list, the folder browser or the deck, so every edge must stay
    //           where it was within the rounding slack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assertBoundsEqual = (what, before, after) => (["left", "top", "right", "bottom"] as const)
    //   .forEach((edge) => expect(after[edge], `${what} ${edge}`).toBeCloseTo(before[edge], 0.5));
    // ```
    /** Asserts that [after] has the same edges as [before] within the rounding slack, naming [what] on failure. */
    private fun assertBoundsEqual(what: String, before: DpRect, after: DpRect) {
        assertEquals("$what left edge", before.left.value, after.left.value, COVER_BOUND_SLACK_DP)
        assertEquals("$what top edge", before.top.value, after.top.value, COVER_BOUND_SLACK_DP)
        assertEquals("$what right edge", before.right.value, after.right.value, COVER_BOUND_SLACK_DP)
        assertEquals("$what bottom edge", before.bottom.value, after.bottom.value, COVER_BOUND_SLACK_DP)
    }

    // What:     `@Test fun theUndoMessageFloatsSixteenDpAboveTheDeck()` checks the distance D29 asks for.
    // Why:      The overlay used to be drawn at the page's bottom edge, where its message covered the deck's mode
    //           control on the folded cover; the gap between the message and the deck's top edge is the whole fix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("16dp above the deck", () => {
    //   render(host); showTrashUndo();
    //   expect(deckBounds().top - messageBounds().bottom).toBeCloseTo(16, 0.5);
    // });
    // ```
    /** With an Undo message shown, its bottom edge sits [FEEDBACK_DECK_GAP] above the deck's top edge. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUndoMessageFloatsSixteenDpAboveTheDeck() {
        controller.openLibrary(alpha(count = 8))
        showHost()
        showTrashUndo()
        /** Distance between the deck's top edge and the message's bottom edge, in dp. */
        val gap: Dp = deckBounds().top - boundsOf(FEEDBACK_MESSAGE_TAG).bottom
        assertEquals(
            "distance between the message's bottom edge and the deck's top edge",
            FEEDBACK_DECK_GAP.value,
            gap.value,
            COVER_BOUND_SLACK_DP,
        )
    }

    // What:     `@Test fun theUndoMessageKeepsItsGapOnATallerDeck()` checks the same gap at a second deck height.
    // Why:      The cover case renders the deck at exactly one height, so a placement that typed the height it measured
    //           there instead of reading the deck's layout would pass it. The deck grows with the text size (D29), so
    //           this case draws the same host at the large text of `PhoneBarsWiringTest` and asks for the same gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the gap holds on a taller deck", () => {
    //   render(host, { fontScale: 1.5 }); showTrashUndo();
    //   expect(deckBounds().top - messageBounds().bottom).toBeCloseTo(16, 0.5);
    // });
    // ```
    /** At the large text size, where the deck is taller, the message's bottom edge still sits the gap above it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUndoMessageKeepsItsGapOnATallerDeck() {
        controller.openLibrary(alpha(count = 8))
        showHost(fontScale = LARGE_TEXT_SCALE)
        showTrashUndo()
        /** The deck's placed box at the large text size, which the message must clear. */
        val deck: DpRect = deckBounds()
        /** Height of that deck, from its two vertical edges, which a zero-height page could not give. */
        val deckHeight: Dp = deck.bottom - deck.top
        /** Distance between the deck's top edge and the message's bottom edge, in dp. */
        val gap: Dp = deck.top - boundsOf(FEEDBACK_MESSAGE_TAG).bottom
        assertTrue(
            "control: the large text size must draw a deck taller than the ${FEEDBACK_DECK_GAP.value} dp gap, " +
                "measured ${deckHeight.value} dp",
            deckHeight > FEEDBACK_DECK_GAP,
        )
        assertEquals(
            "distance between the message's bottom edge and the taller deck's top edge",
            FEEDBACK_DECK_GAP.value,
            gap.value,
            COVER_BOUND_SLACK_DP,
        )
    }

    // What:     `@Test fun theDeckAndTheListKeepTheirBoundsWhileAMessageShows()` checks the no-resize rule of D83.
    // Why:      A placement that reserves the message's height in the page would shrink the track list and move the
    //           deck, and this case fails as soon as that happens on the cover.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no resize", () => {
    //   render(host); const deck = deckBounds(); const list = listBounds();
    //   showTrashUndo(); expectUnchanged(deck, deckBounds()); expectUnchanged(list, listBounds());
    //   dismiss(); expectUnchanged(deck, deckBounds()); expectUnchanged(list, listBounds());
    // });
    // ```
    /** The deck's and the list's bounds are the same with no message, with one shown, and after it is dismissed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theDeckAndTheListKeepTheirBoundsWhileAMessageShows() {
        controller.openLibrary(alpha(count = 8))
        showHost()
        /** The deck's bounds before any message is shown. */
        val deckBefore: DpRect = deckBounds()
        /** The track list's bounds before any message is shown. */
        val listBefore: DpRect = boundsOf(TRACK_LIST_TAG)
        showTrashUndo()
        assertBoundsEqual("deck while a message shows", deckBefore, deckBounds())
        assertBoundsEqual("track list while a message shows", listBefore, boundsOf(TRACK_LIST_TAG))
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.UNDO),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        assertBoundsEqual("deck after the message left", deckBefore, deckBounds())
        assertBoundsEqual("track list after the message left", listBefore, boundsOf(TRACK_LIST_TAG))
    }

    // What:     `@Test fun theFolderPickerKeepsItsBoundsWhileAMessageShows()` checks the no-resize rule for the folder
    //           browser, which D83 names beside the track list.
    // Why:      With the folder picker open the page draws the picker where the track list was, so a placement that
    //           reserved the message's height would shrink the picker's own row instead; the case holds that row's
    //           bounds while the message shows and after it is dismissed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the folder browser keeps its bounds", () => {
    //   render(host); tap(folderTrigger); const picker = pickerBounds();
    //   showTrashUndo(); expectUnchanged(picker, pickerBounds());
    //   dismiss(); expectUnchanged(picker, pickerBounds());
    // });
    // ```
    /** The folder browser's bounds are the same with no message, with one shown, and after it is dismissed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFolderPickerKeepsItsBoundsWhileAMessageShows() {
        controller.openLibrary(alpha(count = 8))
        showHost()
        /** Label of the page the host shows, which the folder trigger's spoken name carries. */
        val pageLabel: String = controller.uiState.pageLabels.getOrNull(controller.uiState.selectedPage).orEmpty()
        // What:     `onNodeWithContentDescription(folderTriggerContentDescription(pageLabel)).performClick()` opens the
        //           picker through the control the user presses.
        // Why:      The host owns the picker's open state, so the case reaches it the way the user does rather than
        //           through a host parameter the screen does not have.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // getByLabelText(`Folder: ${pageLabel}`).click();
        // ```
        composeTestRule.onNodeWithContentDescription(
            folderTriggerContentDescription(pageLabel),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        /** The folder browser's bounds before any message is shown. */
        val pickerBefore: DpRect = folderPickerBounds()
        showTrashUndo()
        assertBoundsEqual("folder browser while a message shows", pickerBefore, folderPickerBounds())
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.UNDO),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        assertBoundsEqual("folder browser after the message left", pickerBefore, folderPickerBounds())
    }

    // What:     `performTouchInput { click(place) }` presses and lifts a finger at a place inside the node, in its pixels.
    // Why:      The message lies over the song list. A tap on its words must not start the song it hides (D227), and the
    //           same tap without the message must start one, or the case would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tapAt(words); expect(chosen).toBeNull(); dismiss(); tapAt(words); expect(chosen).not.toBeNull();
    // ```
    /** A tap on the words of a message stays on the message, and the song under it is not chosen. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapOnTheWordsOfAMessageStaysOnTheMessage() {
        controller.openLibrary(alpha(count = 40))
        showHost()
        showTrashUndo()
        /** Bounds of the message in the window's pixels. */
        val message = composeTestRule.onNode(hasTestTag(FEEDBACK_MESSAGE_TAG), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** A place on the message's words, left of its buttons. */
        val words = Offset(message.left + message.width / 4f, message.center.y)
        composeTestRule.onRoot().performTouchInput { click(words) }
        composeTestRule.waitForIdle()
        assertEquals("no song was chosen", null, controller.uiState.currentIndex)
        composeTestRule.onNodeWithContentDescription(
            feedbackDismissDescription(FeedbackKind.UNDO),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performTouchInput { click(words) }
        composeTestRule.waitForIdle()
        assertTrue("a song lies under the message", controller.uiState.currentIndex != null)
    }

    /** Crease width the Fold reports for its inner display, in physical pixels. */
    private val creasePx: Float = 1_038f

    /** Draws the real window over a vertical crease as wide as the Fold's inner display reports it. */
    private fun showBesideACrease() {
        /** Pixels per dp of this window. */
        val density: Float = composeTestRule.density.density
        /** Half the invented crease width in physical pixels. */
        val halfPx: Int = (creasePx / 2f).toInt()
        /** Centre of the window in physical pixels. */
        val centrePx: Int = (891f * density / 2f).toInt()
        /** The upright fold the platform reports across the window's middle. */
        val fold = object : FoldingFeature {
            override val bounds: android.graphics.Rect =
                android.graphics.Rect(centrePx - halfPx, 0, centrePx + halfPx, 100)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** The one layout report the fake tracker emits. */
        val layout = WindowLayoutInfo(listOf(fold))
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = flowOf(layout)
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = flowOf(layout)
            }
        })
        /** Feedback queue the real window draws. */
        val feedback = FeedbackHostState()
        /** Controller over a fake engine, so no audio device is involved. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.openLibrary(alpha(count = 8))
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.fillMaxSize()) {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { feedback.showFeedback(feedbackFolderOpenFailed()) }
        composeTestRule.waitForIdle()
    }

    /** The message starts clear of the crease in the right half and no deck height lifts it. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w891dp-h891dp-xxhdpi")
    fun theMessageStandsAtTheBottomStartOfTheRightHalfClearOfTheCrease() {
        showBesideACrease()
        val window: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val clear: Float = rightPaneClearance(creaseWidthPx = creasePx, density = composeTestRule.density.density)
            .startDp
        assertTrue("control: the crease asks for more than the ordinary inset", clear > FEEDBACK_EDGE_INSET.value)
        val message: DpRect = boundsOf(FEEDBACK_MESSAGE_TAG)
        assertEquals("start", window.right.value / 2f + clear, message.left.value, 1f)
        assertEquals(
            "bottom",
            (window.bottom - FEEDBACK_EDGE_INSET).value,
            message.bottom.value,
            COVER_BOUND_SLACK_DP,
        )
    }
}
