//! The letter rail follows the letters whose folder names stand in view, scrolling down and up in short and tall windows
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.toSize
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NAME_TARGET_MIN
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import kotlin.math.roundToInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Side of one rail cell in dp. */
private const val CELL_DP: Int = 48

/** Width of the folder pane under test in dp, which is half of the two-pane window's width. */
private const val PANE_WIDTH_DP: Int = 360

/** Width of the two-pane window in dp, so its left folder pane is [PANE_WIDTH_DP] wide. */
private const val WINDOW_WIDTH_DP: Int = PANE_WIDTH_DP * 2

/** A short window whose picker shows about three rail cells, the least height where three letters in view all fit. */
private const val SHORT_WINDOW_HEIGHT_DP: Int = 220

/** A tall window whose rail shows much of the alphabet. */
private const val TALL_WINDOW_HEIGHT_DP: Int = 1200

/** How far one scroll step moves the names list, in dp: one rail cell. */
private const val STEP_DP: Float = 48f

/** Most steps a scroll down or up may take. */
private const val MOST_STEPS: Int = 400

/** Pixels in which a measured edge may differ from a whole-pixel bound. */
private const val TOLERANCE_PX: Float = 1.5f

/** Time in milliseconds the rail's short glide over the shared motion-enter duration is given to finish. */
private const val GLIDE_SETTLE_MS: Long = 200L

/** Longest wait, in milliseconds, for the picker and its rail to show the library. */
private const val SHOW_WAIT_MS: Long = 10_000

/** Top padding of a letter heading above its text, in dp, from the shared folder heading. */
private const val HEADING_TOP_DP: Int = 8

/** Bottom padding of a letter heading below its text, in dp, from the shared folder heading. */
private const val HEADING_BOTTOM_DP: Int = 2

/** The letters of the invented library, one folder name under each. */
private val LETTERS: List<Char> = ('A'..'Z').toList()

/** A drawing of the rail and the letters the names list shows. */
private data class DrawnState(
    /** Letters whose heading or name touches the visible part of the names list. */
    val lettersInView: Set<Char>,
    /** Drawn bounds of every rail cell, in root pixels. */
    val cells: Map<Char, Rect>,
    /** Bounds of the whole picker row, in root pixels. */
    val picker: Rect,
    /** Scroll offset of the rail in pixels, from a whole drawn cell. */
    val railOffsetPx: Int,
)

/** Drives the folder picker in the generated window over a 26-letter library and measures what the person sees. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w720dp-h1200dp-xhdpi")
class FolderRailFollowsNamesWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the window shows. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the window expects. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker(): SemanticsMatcher = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Matches the names list of the folder picker. */
    private fun namesList(): SemanticsMatcher =
        hasScrollToIndexAction() and hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** The placed interaction matching [matcher], which must have one placed node. */
    private fun placedInteraction(matcher: SemanticsMatcher): SemanticsNodeInteraction {
        /** Every node matching, placed or not. */
        val all = composeTestRule.onAllNodes(matcher, useUnmergedTree = true)
        /** Position of the first placed node, or -1. */
        val index: Int = all.fetchSemanticsNodes().indexOfFirst { node -> node.layoutInfo.isPlaced }
        check(index >= 0) { "no placed node matches $matcher" }
        return all[index]
    }

    /** Draws the window in a window of [heightDp] with [current] selected. */
    private fun pane(heightDp: Int, current: String? = null) {
        controller.openLibrary(
            LETTERS.mapIndexed { at, letter ->
                Track(
                    uri = "content://invented/tree/rail-follow/$at/document/0",
                    displayPath = "$letter folder/${titleOf(0)}.mp3",
                )
            },
        )
        if (current != null) {
            controller.selectPage(controller.uiState.pageLabels.indexOf(current))
        }
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(WINDOW_WIDTH_DP.dp, heightDp.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            composeTestRule.onAllNodes(hasText("A folder") and inPicker(), useUnmergedTree = true)
                .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }
        }
    }

    /** Returns whether [rect] overlaps the vertical span of [viewport]. */
    private fun overlapsVertically(rect: Rect, viewport: Rect): Boolean =
        rect.height > 0f && rect.top < viewport.bottom && rect.bottom > viewport.top

    /** Returns bounds of [node] before the viewport clips them, or null when the node was not placed. */
    private fun drawnRect(node: SemanticsNode): Rect? {
        if (!node.layoutInfo.isPlaced || node.size.height <= 0) {
            return null
        }
        return Rect(offset = node.positionInRoot, size = node.size.toSize())
    }

    /** Reads the visible letter set and every rail cell's drawn bounds from the rendered tree. */
    private fun drawnState(): DrawnState {
        /** Bounds of the whole picker row, in root pixels. */
        val picker: Rect = composeTestRule.firstOnScreen(hasOneTagOf(FOLDER_PICKER_TAGS))!!
            .fetchSemanticsNode().boundsInRoot
        /** Bounds of the names list's visible part, in root pixels. */
        val list: Rect = composeTestRule.firstOnScreen(namesList())!!.fetchSemanticsNode().boundsInRoot
        /** Height of one rail cell in pixels. */
        val cellPx: Float = composeTestRule.density.run { CELL_DP.dp.toPx() }
        /** Top padding of a heading row above its text, in pixels. */
        val headingTopPx: Float = composeTestRule.density.run { HEADING_TOP_DP.dp.toPx() }
        /** Bottom padding of a heading row below its text, in pixels. */
        val headingBottomPx: Float = composeTestRule.density.run { HEADING_BOTTOM_DP.dp.toPx() }
        /** Least height of a folder name target, in pixels. */
        val nameTargetPx: Float = composeTestRule.density.run { NAME_TARGET_MIN.toPx() }
        /** Rail cells by their one-letter label, as the 48 dp target around each drawn letter. */
        val cells: Map<Char, Rect> = composeTestRule
            .onAllNodes(
                SemanticsMatcher.keyIsDefined(SemanticsProperties.Selected) and inPicker(),
                useUnmergedTree = false,
            )
            .fetchSemanticsNodes()
            .mapNotNull { node ->
                /** Label text carried by this selectable node. */
                val text: String = node.config.getOrNull(SemanticsProperties.Text)
                    ?.joinToString("") { part -> part.text }
                    ?: return@mapNotNull null
                if (text.length != 1) {
                    return@mapNotNull null
                }
                /** Letter of a rail cell. */
                val letter: Char = text[0]
                if (letter !in LETTERS) {
                    return@mapNotNull null
                }
                /** Drawn bounds of the letter, whose semantics moved from the target onto the text. */
                val letterBounds: Rect = drawnRect(node) ?: return@mapNotNull null
                /** Top of the 48 dp target that centers the drawn letter. */
                val targetTop: Float = letterBounds.top - (cellPx - letterBounds.height) / 2f
                letter to Rect(
                    left = letterBounds.left,
                    top = targetTop,
                    right = letterBounds.right,
                    bottom = targetTop + cellPx,
                )
            }
            .toMap()
        /** Letters whose heading or name touches the visible part of the names list. */
        val inView: Set<Char> = LETTERS.filter { letter ->
            /** Heading node of the letter, when composed, with its row padding around the drawn text. */
            val headingSeen: Boolean = composeTestRule
                .onAllNodes(
                    hasText(letter.toString()) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and inPicker(),
                    useUnmergedTree = true,
                )
                .fetchSemanticsNodes()
                .any { node ->
                    /** Drawn bounds of the heading text before clipping. */
                    val textRect: Rect = drawnRect(node) ?: return@any false
                    /** Bounds of the heading row that the rail rule measures. */
                    val rowRect: Rect = Rect(
                        left = textRect.left,
                        top = textRect.top - headingTopPx,
                        right = textRect.right,
                        bottom = textRect.bottom + headingBottomPx,
                    )
                    overlapsVertically(rowRect, list)
                }
            /** Folder name target of the letter, when composed, as the target around its drawn text. */
            val nameSeen: Boolean = composeTestRule
                .onAllNodes(hasText("$letter folder") and inPicker(), useUnmergedTree = false)
                .fetchSemanticsNodes()
                .any { node ->
                    /** Drawn bounds of the folder name text before clipping. */
                    val textRect: Rect = drawnRect(node) ?: return@any false
                    /** Height of the target that centers the drawn text. */
                    val targetPx: Float = maxOf(nameTargetPx, textRect.height)
                    /** Vertical center of the drawn text and its target. */
                    val centerY: Float = (textRect.top + textRect.bottom) / 2f
                    /** Bounds of the folder name target that the rail rule measures. */
                    val targetRect: Rect = Rect(
                        left = textRect.left,
                        top = centerY - targetPx / 2f,
                        right = textRect.right,
                        bottom = centerY + targetPx / 2f,
                    )
                    overlapsVertically(targetRect, list)
                }
            headingSeen || nameSeen
        }.toSet()
        /** First whole rail cell, which gives the rail's offset from its content top. */
        val whole: Map.Entry<Char, Rect> = cells.entries.firstOrNull { (_, rect) ->
            rect.height >= cellPx - TOLERANCE_PX &&
                rect.top >= picker.top - TOLERANCE_PX &&
                rect.bottom <= picker.bottom + TOLERANCE_PX
        } ?: error("no whole rail cell in $cells")
        /** Position of that cell in rail order. */
        val at: Int = LETTERS.indexOf(whole.key)
        /** Rail offset in pixels: content top of the cell minus where it is drawn in the picker. */
        val offsetPx: Int = (at * cellPx - (whole.value.top - picker.top)).roundToInt()
        return DrawnState(lettersInView = inView, cells = cells, picker = picker, railOffsetPx = offsetPx)
    }

    /** Asserts every letter whose heading or name is in view stands whole on the rail. */
    private fun assertLettersWhole(state: DrawnState) {
        /** Height of one rail cell in pixels. */
        val cellPx: Float = composeTestRule.density.run { CELL_DP.dp.toPx() }
        for (letter in state.lettersInView) {
            /** Drawn cell of the letter. */
            val rect: Rect = state.cells[letter] ?: error("rail cell $letter is not drawn")
            assertTrue(
                "letter $letter is cut on the rail: $rect in ${state.picker}; " +
                    "visible=${state.lettersInView} offset=${state.railOffsetPx}",
                rect.height >= cellPx - TOLERANCE_PX &&
                    rect.top >= state.picker.top - TOLERANCE_PX &&
                    rect.bottom <= state.picker.bottom + TOLERANCE_PX,
            )
        }
    }

    /** The offset the rule asks for, from rail offsets and the visible letters' drawn places. */
    private fun expectedOffset(previous: DrawnState, currentLetters: Set<Char>): Int {
        if (currentLetters.isEmpty()) {
            return previous.railOffsetPx
        }
        /** Height of one rail cell in pixels. */
        val cellPx: Int = composeTestRule.density.run { CELL_DP.dp.toPx() }.roundToInt()
        /** First visible letter in rail order. */
        val first: Int = LETTERS.indexOf(currentLetters.min())
        /** Last visible letter in rail order. */
        val last: Int = LETTERS.indexOf(currentLetters.max())
        /** Whole rail content height. */
        val contentPx: Int = LETTERS.size * cellPx
        /** Rail viewport height. */
        val heightPx: Int = previous.picker.height.roundToInt()
        /** Greatest offset the rail can scroll to. */
        val maxOffset: Int = maxOf(0, contentPx - heightPx)
        /** Least offset that shows the last letter whole. */
        val low: Int = maxOf(0, (last + 1) * cellPx - heightPx)
        /** Greatest offset that shows the first letter whole. */
        val high: Int = minOf(maxOffset, first * cellPx)
        return if (low <= high) {
            previous.railOffsetPx.coerceIn(low, high)
        } else {
            minOf(maxOffset, maxOf(0, first * cellPx))
        }
    }

    /** Asserts the rail did not move unless the new set of letters was not already whole on it. */
    private fun assertMovesOnlyWhenNeeded(previous: DrawnState, current: DrawnState) {
        if (current.lettersInView == previous.lettersInView) {
            assertEquals("rail moved although the letters in view did not change", previous.railOffsetPx, current.railOffsetPx)
            return
        }
        /** Height of one rail cell in pixels. */
        val cellPx: Float = composeTestRule.density.run { CELL_DP.dp.toPx() }
        /** Whether the new letters were already whole on the rail before the scroll step. */
        val alreadyWhole: Boolean = current.lettersInView.all { letter ->
            /** Their cell bounds before this step. */
            val rect: Rect? = previous.cells[letter]
            rect != null &&
                rect.height >= cellPx - TOLERANCE_PX &&
                rect.top >= previous.picker.top - TOLERANCE_PX &&
                rect.bottom <= previous.picker.bottom + TOLERANCE_PX
        }
        if (alreadyWhole) {
            assertEquals("rail moved although every letter in view was already whole", previous.railOffsetPx, current.railOffsetPx)
        } else {
            assertEquals(
                "rail did not move to the shortest offset showing the letters in view",
                expectedOffset(previous, current.lettersInView),
                current.railOffsetPx,
            )
        }
    }

    /** Current scroll value of the names list, in pixels. */
    private fun scrollValue(): Float = placedInteraction(namesList())
        .fetchSemanticsNode()
        .config[SemanticsProperties.VerticalScrollAxisRange]
        .value()

    /** Moves the names list by [deltaPx] and returns whether its scroll value changed. */
    private fun scrollBy(deltaPx: Float): Boolean {
        /** Scroll value before the step. */
        val before: Float = scrollValue()
        placedInteraction(namesList())
            .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, deltaPx) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(GLIDE_SETTLE_MS)
        composeTestRule.waitForIdle()
        return scrollValue() != before
    }

    /** Scrolls the names all the way down and back up, checking the rail at every step. */
    private fun checkFullScroll(heightDp: Int) {
        pane(heightDp)
        /** Height of one scroll step in pixels. */
        val stepPx: Float = composeTestRule.density.run { STEP_DP.dp.toPx() }
        /** State drawn now. */
        var current: DrawnState = drawnState()
        assertLettersWhole(current)
        /** Number of scroll steps taken, so a stuck loop ends. */
        var steps: Int = 0
        while (steps < MOST_STEPS) {
            /** Whether the list scrolled down. */
            val moved: Boolean = scrollBy(stepPx)
            /** State after the step. */
            val next: DrawnState = drawnState()
            assertLettersWhole(next)
            assertMovesOnlyWhenNeeded(current, next)
            current = next
            steps += 1
            if (!moved) {
                break
            }
        }
        assertTrue("the names list did not reach its end", steps < MOST_STEPS)
        while (steps < MOST_STEPS) {
            /** Whether the list scrolled up. */
            val moved: Boolean = scrollBy(-stepPx)
            /** State after the step. */
            val next: DrawnState = drawnState()
            assertLettersWhole(next)
            assertMovesOnlyWhenNeeded(current, next)
            current = next
            steps += 1
            if (!moved) {
                break
            }
        }
        assertTrue("the names list did not return to its start", steps < MOST_STEPS)
        assertTrue("scrolled through no letters", current.lettersInView.isNotEmpty())
    }

    /** In a short window the rail follows the names down and up, every visible letter whole. */
    @Test
    fun aShortWindowFollowsTheNamesDownAndUp() = checkFullScroll(SHORT_WINDOW_HEIGHT_DP)

    /** In a tall window the rail follows the names down and up, every visible letter whole. */
    @Test
    fun aTallWindowFollowsTheNamesDownAndUp() = checkFullScroll(TALL_WINDOW_HEIGHT_DP)

    /** Opening on a folder far down the alphabet puts its letter on the rail at once. */
    @Test
    fun opensWithTheCurrentFoldersLetterOnTheRail() {
        pane(heightDp = SHORT_WINDOW_HEIGHT_DP, current = "M folder")
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            /** Rail and names as drawn now. */
            val state: DrawnState = drawnState()
            'M' in state.lettersInView && state.railOffsetPx > 0
        }
        composeTestRule.waitForIdle()
        /** Rail and names as drawn at opening. */
        val state: DrawnState = drawnState()
        assertTrue("folders under M are in view: ${state.lettersInView}", 'M' in state.lettersInView)
        assertTrue("the rail moved from the top: ${state.railOffsetPx}", state.railOffsetPx > 0)
        assertLettersWhole(state)
    }

    /** A tap on a rail letter scrolls the names there and the rail follows once they arrive. */
    @Test
    fun aRailTapMovesTheRailToTheTappedLetter() {
        pane(heightDp = SHORT_WINDOW_HEIGHT_DP)
        placedInteraction(
            hasText("C") and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton) and inPicker(),
        ).performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            'C' in drawnState().lettersInView
        }
        composeTestRule.waitForIdle()
        /** Rail and names as drawn after the tap arrived. */
        val state: DrawnState = drawnState()
        assertTrue("folders under C are in view: ${state.lettersInView}", 'C' in state.lettersInView)
        assertLettersWhole(state)
    }
}
