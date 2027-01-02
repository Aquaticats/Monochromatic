// Wiring cases of the phone's top bar and deck at large text, rendered for real under Robolectric with native graphics:
// the deck keeps a gutter on both sides, its transport row and mode control do not touch, and a short folder title
// keeps its caret beside it instead of under it.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `coverTopRow` and `transportDeck` of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.Spacer
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.theme.fromRgbInt
import dev.monochromatic.musicplayer.LocalThemePalette
import dev.monochromatic.musicplayer.LocalThemeRoles
import dev.monochromatic.musicplayer.MODE_SLIDE_MILLIS
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.theme.RoleSet
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.ThemePalette
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.transportDeck
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of a 485 dp wide phone at one physical pixel per dp, so a pixel is a dp. */
private const val PHONE_QUALIFIER = "w485dp-h1080dp-mdpi"

/** Width of the phone in dp, from the qualifier above. */
private const val PHONE_WIDTH_DP: Float = 485f

/** Font scale at which the stacked deck and the two-line top bar apply, as on the reporting phone. */
private const val LARGE_TEXT_SCALE: Float = 1.5f

/** Least gutter in dp between the deck's content and the screen edge, equal to the list rows' inset. */
private const val DECK_GUTTER_DP: Float = 16f

/** Least gap in dp between the transport buttons and the mode control. */
private const val CONTROL_GAP_DP: Float = 16f

/** Slack in dp for sizes that must be equal; layout rounds each edge to a pixel, and a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Tallest the folder trigger may be for a one-line title at large text: the 48 dp target with room to round. */
private const val ONE_LINE_TRIGGER_MAX_DP: Float = 60f

/**
 * Qualifier of a window whose transport buttons no longer fit beside the mode control, so the mode control gets a row
 * of its own, while the four segments still fit one row inside it.
 */
private const val OWN_ROW_QUALIFIER = "w650dp-h1000dp-mdpi"

/** Font scale of the ordinary text size the own-row cases render at. */
private const val ORDINARY_TEXT_SCALE: Float = 1f

/** One dp of overlap between two neighbouring mode segments, which shares their outlines' hairline. */
private const val SEGMENT_OVERLAP_DP: Float = 1f

/** Shared edges of the four mode segments in one row: three. */
private const val SHARED_EDGE_COUNT: Float = 3f

/** Spoken name of each mode segment, in the control's order, which the geometry cases read. */
private val SEGMENT_LABELS: List<String> = listOf(
    "Repeat track",
    "Play in order",
    "Shuffle $SHORT_FOLDER",
    "Shuffle all folders",
)

/** Name of the invented folder, short enough to fit one line at large text. */
private const val SHORT_FOLDER = "Music"

/** Distinguish the playing folder from the visible folder and the hidden Shuffle measurement probes. */
private const val PLAYING_FOLDER = "Album"

/** Name of the invented folder, too long to fit beside the three actions at large text. */
private const val LONG_FOLDER = "Aster Vale with a very long invented folder name that cannot fit beside the actions"

/** Known length of the invented deck's song, so the total clock has digits to measure. */
private const val KNOWN_LENGTH_SEC: Double = 90.0

// What:     `class PhoneBarsWiringTest` groups the cases of the phone's deck and top bar at large text.
// Why:      The layout rules are pure and tested on the JVM; these cases pin that the composables really apply them,
//           through the bounds the screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("phone bars wiring", () => { /* cases rendered with a test renderer and read back as bounds */ });
// ```
/** Renders the cover top row and the deck at the reporting phone's width and font scale and asserts their bounds. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_QUALIFIER)
class PhoneBarsWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Renders the top row, titled [folder], above the deck, the way the phone's cover screen stacks them. */
    private fun renderPhoneScreen(folder: String = SHORT_FOLDER) {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = LARGE_TEXT_SCALE),
                ) {
                    Column(modifier = Modifier.fillMaxSize()) {
                        coverTopRow(
                            folderTitle = folder,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                        )
                        Spacer(modifier = Modifier.weight(1f))
                        transportDeck(
                            model = TransportDeckModel(
                                title = "",
                                subtitle = "",
                                positionSec = 0.0,
                                durationSec = KNOWN_LENGTH_SEC,
                                playing = false,
                                mode = PlaybackMode.IN_ORDER,
                                shuffleFolderLabel = SHORT_FOLDER,
                            ),
                            actions = TransportDeckActions(
                                onSeek = { },
                                onPrevious = { },
                                onTogglePlay = { },
                                onNext = { },
                                onSelectMode = { },
                            ),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
    }

    /**
     * Returns the bounds in pixels (dp here) of the one node labelled [description] that the screen shows.
     *
     * The deck measures a probe of its transport and mode controls before it picks an arrangement, and the probe's
     * semantics stay in the tree unplaced, so a label matches twice and only the placed node is on screen.
     */
    private fun placedBounds(description: String): Rect = composeTestRule
        .onAllNodesWithContentDescription(description)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }
        .boundsInRoot

    @Test
    fun theModeControlOuterEdgesMatchTheClocks() {
        renderPhoneScreen()
        val elapsed = composeTestRule.onNodeWithTag("elapsed-text", useUnmergedTree = true).getUnclippedBoundsInRoot()
        val total = composeTestRule.onNodeWithTag("total-text", useUnmergedTree = true).getUnclippedBoundsInRoot()
        val firstSegment = placedBounds("Repeat track")
        val lastSegment = placedBounds("Shuffle all folders")
        assertTrue(
            "elapsed clock starts ${elapsed.left.value} dp from the edge",
            elapsed.left.value >= DECK_GUTTER_DP - EDGE_SLACK_DP,
        )
        assertTrue(
            "total clock ends ${PHONE_WIDTH_DP - total.right.value} dp from the edge",
            PHONE_WIDTH_DP - total.right.value >= DECK_GUTTER_DP - EDGE_SLACK_DP,
        )
        // D136: the mode control's outer edges line up with the clocks' outer edges, not merely with the gutter.
        assertTrue(
            "mode control starts at ${firstSegment.left}, the elapsed clock at ${elapsed.left}",
            abs(firstSegment.left - elapsed.left.value) <= EDGE_SLACK_DP,
        )
        assertTrue(
            "mode control ends at ${lastSegment.right}, the total clock at ${total.right}",
            abs(lastSegment.right - total.right.value) <= EDGE_SLACK_DP,
        )
    }

    @Test
    fun theTransportButtonsAndTheModeControlAreSeparated() {
        renderPhoneScreen()
        val next = placedBounds("Next track")
        val firstSegment = placedBounds("Repeat track")
        val gap = firstSegment.top - next.bottom
        assertTrue("transport buttons end $gap dp above the mode control", gap >= CONTROL_GAP_DP - EDGE_SLACK_DP)
    }

    @Test
    fun aShortFolderTitleSharesTheRowWithTheActions() {
        renderPhoneScreen()
        val trigger = placedBounds("Folder: $SHORT_FOLDER")
        val settings = placedBounds("Settings")
        assertTrue(
            "settings starts ${settings.top} dp down, below the title's bottom at ${trigger.bottom} dp",
            settings.top < trigger.bottom,
        )
    }

    @Test
    fun aLongFolderTitleStaysOnOneLineBesideTheActions() {
        renderPhoneScreen(folder = LONG_FOLDER)
        val trigger = placedBounds("Folder: $LONG_FOLDER")
        val search = placedBounds("Search music")
        val settings = placedBounds("Settings")
        val height = trigger.bottom - trigger.top
        assertTrue("folder trigger is $height dp tall for a long title", height <= ONE_LINE_TRIGGER_MAX_DP)
        assertTrue(
            "settings starts ${settings.top} dp down, below the title's bottom at ${trigger.bottom} dp",
            settings.top < trigger.bottom,
        )
        assertTrue(
            "title ends ${trigger.right} dp across, past the search button at ${search.left} dp",
            trigger.right <= search.left + EDGE_SLACK_DP,
        )
    }

    @Test
    fun aShortFolderTitleDoesNotReserveASecondLine() {
        renderPhoneScreen()
        val trigger = composeTestRule.onNodeWithContentDescription("Folder: $SHORT_FOLDER").getUnclippedBoundsInRoot()
        val height = trigger.bottom.value - trigger.top.value
        assertTrue("folder trigger is $height dp tall for a one-line title", height <= ONE_LINE_TRIGGER_MAX_DP)
    }
}

// What:     `class DeckOwnRowWiringTest` groups the D136 cases of a deck whose mode control has its own row.
// Why:      The mode control spans the seek row only where the transport buttons no longer share a line with it, and
//           the one-row arrangement inside it can then be measured.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("own-row mode control", () => { /* rendered in a window that stacks the two groups */ });
// ```
/** Palette whose ink roles are magenta, matching the own-row scheme, so the generated panel paints the same ink. */
private val OWN_ROW_PALETTE: ThemePalette = ThemePalette(
    dark = ownRowRoles(dark = true),
    light = ownRowRoles(dark = false),
)

/** Baseline roles of one appearance with the magenta ink roles of the own-row scheme. */
private fun ownRowRoles(dark: Boolean): RoleSet {
    val base = if (dark) dev.monochromatic.musicplayer.FALLBACK_BASELINE_PALETTE.dark else dev.monochromatic.musicplayer.FALLBACK_BASELINE_PALETTE.light
    val magenta = Srgb8.fromRgbInt(0xFFFF00FF.toInt())
    return RoleSet(
        canvas = base.canvas, deck = base.deck, currentRow = base.currentRow, surfaceHigh = base.surfaceHigh,
        onSurface = magenta, onSurfaceVariant = base.onSurfaceVariant, outline = base.outline,
        outlineVariant = base.outlineVariant, primary = base.primary, onPrimary = base.onPrimary,
        secondaryContainer = base.secondaryContainer, secondaryContainerHovered = base.secondaryContainerHovered,
        secondaryContainerPressed = base.secondaryContainerPressed, onSecondaryContainer = magenta,
        matchFill = base.matchFill, error = base.error, errorContainer = base.errorContainer,
        onErrorContainer = base.onErrorContainer,
    )
}

/** Renders the deck in a window wide enough for one mode row and too narrow for the shared transport line. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = OWN_ROW_QUALIFIER)
class DeckOwnRowWiringTest {
    /** A single LONG_FOLDER now fits on two lines. A full heading must exceed both lines. */
    private val fullTitle = "$LONG_FOLDER ($LONG_FOLDER)"

    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Renders the deck across the whole window at ordinary text, with [mode] in effect. */
    private fun renderDeck(mode: () -> PlaybackMode) {
        composeTestRule.setContent {
            // Mark only the glyphs so the test can distinguish them from the deck's separate theme role.
            val scheme = darkColorScheme(onSurface = Color.Magenta, onSecondaryContainer = Color.Magenta)
            MaterialTheme(colorScheme = scheme) {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = ORDINARY_TEXT_SCALE),
                    // The generated panel reads its colours from the palette, so the palette carries the scheme's
                    // magenta ink roles the way the scheme does.
                    LocalThemePalette provides OWN_ROW_PALETTE,
                    LocalThemeRoles provides OWN_ROW_PALETTE.light,
                ) {
                    transportDeck(
                        model = TransportDeckModel(
                            title = fullTitle,
                            folderLabel = PLAYING_FOLDER,
                            subtitle = "",
                            positionSec = 0.0,
                            durationSec = KNOWN_LENGTH_SEC,
                            playing = false,
                            mode = mode(),
                            shuffleFolderLabel = SHORT_FOLDER,
                        ),
                        actions = TransportDeckActions(
                            onSeek = { },
                            onPrevious = { },
                            onTogglePlay = { },
                            onNext = { },
                            onSelectMode = { },
                            onRevealFolder = { },
                            onRevealPlaying = { },
                        ),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
    }

    /** Returns the bounds in pixels (dp here) of the one node labelled [description] that the screen shows. */
    private fun placedBounds(description: String): Rect = composeTestRule
        .onAllNodesWithContentDescription(description)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }
        .boundsInRoot

    /** Bounds of the deck's own [tag] column: the heading glyphs are drawn, not spoken as text. */
    private fun headingColumnBounds(tag: String): Rect = composeTestRule
        .onAllNodes(hasTestTag(tag) and hasAnyAncestor(hasTestTag(TRANSPORT_DECK_TAG)), useUnmergedTree = true)
        .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }
        .boundsInRoot

    @Test
    fun theFullHeadingTextAlignsWithTheModeRowInsideTheClickTargets() {
        renderDeck { PlaybackMode.IN_ORDER }
        val folder = headingColumnBounds("folder-text")
        val title = headingColumnBounds("title-text")
        assertEquals(placedBounds("Repeat track").left, folder.left, EDGE_SLACK_DP)
        assertEquals(placedBounds("Shuffle all folders").right, title.right, EDGE_SLACK_DP)
    }

    @Test
    fun theModeRowSpansTheClocksAndTheShuffleSegmentTakesTheWidthLeft() {
        renderDeck { PlaybackMode.IN_ORDER }
        val elapsed = composeTestRule.onNodeWithTag("elapsed-text", useUnmergedTree = true).getUnclippedBoundsInRoot()
        val total = composeTestRule.onNodeWithTag("total-text", useUnmergedTree = true).getUnclippedBoundsInRoot()
        val repeat = placedBounds("Repeat track")
        val inOrder = placedBounds("Play in order")
        val shuffle = placedBounds("Shuffle $SHORT_FOLDER")
        val shuffleAll = placedBounds("Shuffle all folders")
        val next = placedBounds("Next track")
        // The case only measures what D136 describes when the mode control has a row of its own.
        assertTrue("transport ends at ${next.bottom}, segments start at ${repeat.top}", next.bottom < repeat.top)
        // One row: every segment shares the row's top edge.
        for ((name, segment) in listOf("Repeat" to repeat, "In order" to inOrder, "Shuffle" to shuffle, "all" to shuffleAll)) {
            assertTrue(
                "$name starts at ${segment.top} dp, the row at ${repeat.top} dp",
                abs(segment.top - repeat.top) <= EDGE_SLACK_DP,
            )
        }
        // D136: the row spans the deck's content width, so its outer edges are the clocks' outer edges.
        assertTrue(
            "row starts at ${repeat.left}, the elapsed clock at ${elapsed.left}",
            abs(repeat.left - elapsed.left.value) <= EDGE_SLACK_DP,
        )
        assertTrue(
            "row ends at ${shuffleAll.right}, the total clock at ${total.right}",
            abs(shuffleAll.right - total.right.value) <= EDGE_SLACK_DP,
        )
        // D136: Repeat, In order and Shuffle all keep natural widths and Shuffle takes what they leave. The row's
        // segments overlap at each shared edge.
        val rowWidth = total.right.value - elapsed.left.value
        val others = repeat.width + inOrder.width + shuffleAll.width
        assertEquals(
            "shuffle takes ${shuffle.width} dp of a $rowWidth dp row",
            rowWidth - others + SEGMENT_OVERLAP_DP * SHARED_EDGE_COUNT,
            shuffle.width,
            2 * EDGE_SLACK_DP,
        )
        assertTrue(
            "shuffle takes ${shuffle.width} dp, more than In order's ${inOrder.width} dp",
            shuffle.width > inOrder.width,
        )
    }

    /** Columns painted in the fixture's glyph color, independent of the system background. */
    private fun ink(bounds: Rect): IntRange {
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        val columns = (bounds.left.toInt() until bounds.right.toInt()).filter { x ->
            (bounds.top.toInt() until bounds.bottom.toInt()).any { y ->
                val color = pixels[x, y]
                minOf(color.red, color.blue) - color.green > 0.5f
            }
        }
        assertTrue("expected a visible label in $bounds", columns.isNotEmpty())
        return columns.first()..columns.last()
    }

    /** Check actual pixels because the accessible bounds alone include the unused check slot. */
    @Test
    fun theCheckAndLabelSlideTogetherInsideTheSameButton() {
        val mode = mutableStateOf(PlaybackMode.REPEAT)
        renderDeck { mode.value }
        val label = "Shuffle $SHORT_FOLDER"
        val bounds = placedBounds(label)
        val plain = ink(bounds)
        // At mdpi allow side bearings and the rounding of the two text runs.
        val bearingSlack = 3f
        assertEquals(bounds.center.x, (plain.first + plain.last + 1) / 2f, bearingSlack)
        val clock = composeTestRule.mainClock
        clock.autoAdvance = false
        try {
            composeTestRule.runOnIdle { mode.value = PlaybackMode.SHUFFLE_PAGE }
            clock.advanceTimeByFrame()
            // The mode row is subcomposed during Android layout. Draw each frame so the new target reaches
            // the row before measuring its motion, even when the host defers the layout pass.
            composeTestRule.waitForIdle()
            val start = clock.currentTime
            val frames = mutableListOf<IntRange>()
            while (clock.currentTime - start < MODE_SLIDE_MILLIS) {
                clock.advanceTimeByFrame()
                frames.add(ink(bounds))
                assertEquals(bounds, placedBounds(label))
            }
            clock.advanceTimeBy(MODE_SLIDE_MILLIS.toLong())
            val checked = ink(bounds)
            assertTrue(
                "name should slide $plain through $frames to $checked",
                frames.any { it.last > plain.last && it.last < checked.last },
            )
            assertTrue("check appears beside the name", checked.first < plain.first)
            assertEquals(bounds.center.x, (checked.first + checked.last + 1) / 2f, bearingSlack)
            assertEquals(bounds, placedBounds(label))
        } finally {
            clock.autoAdvance = true
        }
    }

    @Test
    fun theSegmentsKeepTheirWidthsWhenTheModeChanges() {
        val mode = mutableStateOf(PlaybackMode.IN_ORDER)
        renderDeck { mode.value }
        val before: Map<String, Float> = SEGMENT_LABELS.associateWith { label -> placedBounds(label).width }
        composeTestRule.runOnIdle { mode.value = PlaybackMode.SHUFFLE_ALL }
        for (label in SEGMENT_LABELS) {
            val after: Float = placedBounds(label).width
            assertEquals(
                "$label changes width when the mode moves",
                before.getValue(label),
                after,
                2 * EDGE_SLACK_DP,
            )
        }
    }
}
