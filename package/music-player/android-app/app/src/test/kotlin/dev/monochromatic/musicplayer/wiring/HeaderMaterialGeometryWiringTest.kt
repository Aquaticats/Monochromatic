// The header geometry Android kept from its old Material drawing: the Open pill's visible height and
// glyph-only circle, the Material button's growth with large text, the unfolded top bar's 56 dp floor and
// its gap between a pane title and the actions beside it.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.unfoldedFoldersHeader
import dev.monochromatic.musicplayer.unfoldedTrackHeader
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** 411 dp phone at one physical pixel per dp, so a pixel is a dp. */
private const val PHONE_QUALIFIERS: String = "w411dp-h891dp-mdpi"

/** Wide window where the labelled Open action still fits beside a title at 200 percent text. */
private const val WIDE_QUALIFIERS: String = "w851dp-h800dp-mdpi"

/** Slack in dp for an edge rounded to a whole pixel. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Shared element id of the Open pill's visible tonal shape. */
private const val PILL_TAG: String = "pill"

/** Shared element id of the Open pill's folder glyph. */
private const val OPEN_GLYPH_TAG: String = "open-glyph"

/** Shared element id of the unfolded right pane's heading. */
private const val PANE_TITLE_TAG: String = "pane-title"

/** Test tag of the one dp box placed right after a header, whose top is the header's height. */
private const val BELOW_TAG: String = "below-header"

/** Android's old Material top bar height in dp, below the system bars. */
private const val TOP_BAR_MIN_HEIGHT_DP: Float = 56f

/** Visible height in dp of the old Material tonal Open button at 100 percent text. */
private const val OPEN_PILL_HEIGHT_DP: Float = 48f

/** Visible height in dp of the old Material tonal Open button at 200 percent text. */
private const val OPEN_PILL_LARGE_TEXT_HEIGHT_DP: Float = 54f

/** Side in dp of the old Material icon-only Open button's circle and its 24 dp glyph. */
private const val OPEN_ICON_ONLY_SIZE_DP: Float = 48f
private const val OPEN_ICON_ONLY_GLYPH_DP: Float = 24f

/** Gap in dp Android's old unfolded right header kept between its title and the actions' targets. */
private const val UNFOLDED_TITLE_ACTION_GAP_DP: Float = 8f

/** Folder title that fits beside the labelled Open action on a phone. */
private const val FITTING_TITLE: String = "Music"

/** Folder title that drops the Open action's label at 411 dp and 100 percent text. */
private const val LONG_TITLE: String = "Aster Vale Studio and the long way home"

/** Renders the header geometry cases over the real Android wrappers. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_QUALIFIERS)
class HeaderMaterialGeometryWiringTest {
    /** Compose rule that hosts each case's content. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Returns the placed bounds of the single node with [tag] in root pixels, which are dp here. */
    private fun placedBounds(tag: String): Rect =
        composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }
            .boundsInRoot

    /** Draws the cover top row over a [widthDp] box with [fontScale] and [title]. */
    private fun renderCover(widthDp: Int, fontScale: Float, title: String) {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = fontScale),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.width(widthDp.dp)) {
                        coverTopRow(
                            folderTitle = title,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The labelled Open pill keeps the old Material button's 48 dp visible height at 100 percent text. */
    @Test
    fun theLabelledOpenPillKeepsItsMaterialHeight() {
        renderCover(widthDp = 411, fontScale = 1f, title = FITTING_TITLE)
        /** Placed bounds of the visible tonal pill. */
        val pill: Rect = placedBounds(PILL_TAG)
        assertEquals(
            "the labelled Open pill is ${pill.height} dp tall",
            OPEN_PILL_HEIGHT_DP,
            pill.height,
            EDGE_SLACK_DP,
        )
    }

    /** The glyph-only Open button keeps the old Material icon button's 48 dp circle and 24 dp glyph. */
    @Test
    fun theGlyphOnlyOpenButtonKeepsItsMaterialCircleAndGlyph() {
        renderCover(widthDp = 411, fontScale = 1f, title = LONG_TITLE)
        /** Placed bounds of the visible circle. */
        val pill: Rect = placedBounds(PILL_TAG)
        assertEquals("the glyph-only pill width", OPEN_ICON_ONLY_SIZE_DP, pill.width, EDGE_SLACK_DP)
        assertEquals("the glyph-only pill height", OPEN_ICON_ONLY_SIZE_DP, pill.height, EDGE_SLACK_DP)
        /** Placed bounds of the folder glyph inside the circle. */
        val glyph: Rect = placedBounds(OPEN_GLYPH_TAG)
        assertEquals("the glyph-only icon width", OPEN_ICON_ONLY_GLYPH_DP, glyph.width, EDGE_SLACK_DP)
        assertEquals("the glyph-only icon height", OPEN_ICON_ONLY_GLYPH_DP, glyph.height, EDGE_SLACK_DP)
    }

    /** At 200 percent text the labelled pill grows as the old Material button did and the bar keeps 56 dp. */
    @Test
    @Config(qualifiers = WIDE_QUALIFIERS)
    fun theLabelledOpenPillGrowsWithLargeText() {
        renderCover(widthDp = 851, fontScale = 2f, title = FITTING_TITLE)
        /** Placed bounds of the visible tonal pill. */
        val pill: Rect = placedBounds(PILL_TAG)
        assertEquals(
            "the labelled Open pill is ${pill.height} dp tall at 200 percent text",
            OPEN_PILL_LARGE_TEXT_HEIGHT_DP,
            pill.height,
            EDGE_SLACK_DP,
        )
    }

    /** The unfolded pane title keeps the old 8 dp gap before the action targets, so its room ends there. */
    @Test
    fun theUnfoldedTrackTitleKeepsItsGapBeforeTheActions() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.fillMaxWidth()) {
                        unfoldedTrackHeader(folderTitle = LONG_TITLE, onSettings = { }, onSearch = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Placed cell of the right pane's title. */
        val title: Rect = placedBounds(PANE_TITLE_TAG)
        /** Width left after the 16 dp start, 8 dp end, 48 dp search, 8 dp action gap, 48 dp settings and 8 dp title gap. */
        val expectedWidth: Float = 411f - 16f - 8f - 48f - 8f - 48f - UNFOLDED_TITLE_ACTION_GAP_DP
        assertEquals(
            "the unfolded track title cell is ${title.width} dp wide",
            expectedWidth,
            title.width,
            EDGE_SLACK_DP,
        )
    }

    /** Draws one unfolded pane header over a one dp marker at each of [scales] and returns each marker top. */
    private fun headerHeightsAt(scales: List<Float>, rightPane: Boolean): List<Float> {
        /** Text scale applied to the composition, changed between reads. */
        var textScale by mutableStateOf(scales.first())
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = textScale),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Column(modifier = Modifier.width(411.dp)) {
                        if (rightPane) {
                            unfoldedTrackHeader(folderTitle = FITTING_TITLE, onSettings = { }, onSearch = { })
                        } else {
                            unfoldedFoldersHeader(title = FITTING_TITLE, onOpen = { })
                        }
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(1.dp)
                                .testTag(BELOW_TAG),
                        )
                    }
                }
            }
        }
        /** Header heights in dp, one for each requested text scale. */
        val heights = mutableListOf<Float>()
        for (scale in scales) {
            composeTestRule.runOnIdle { textScale = scale }
            composeTestRule.waitForIdle()
            /** Top edge of the marker, which is the header's height in dp. */
            val below: Float = composeTestRule.onNodeWithTag(BELOW_TAG, useUnmergedTree = true)
                .getUnclippedBoundsInRoot().top.value
            heights.add(below)
        }
        return heights
    }

    /** The unfolded left pane header keeps Android's 56 dp top bar at 100 and 200 percent text. */
    @Test
    fun theUnfoldedFoldersHeaderKeepsItsTopBarHeight() {
        /** Requested text scales. */
        val scales = listOf(1f, 2f)
        /** Header heights at those scales. */
        val heights = headerHeightsAt(scales = scales, rightPane = false)
        for (index in scales.indices) {
            assertEquals(
                "the unfolded folders header is ${heights[index]} dp tall at text scale ${scales[index]}",
                TOP_BAR_MIN_HEIGHT_DP,
                heights[index],
                EDGE_SLACK_DP,
            )
        }
    }

    /** The unfolded right pane header keeps Android's 56 dp top bar at 100 and 200 percent text. */
    @Test
    fun theUnfoldedTrackHeaderKeepsItsTopBarHeight() {
        /** Requested text scales. */
        val scales = listOf(1f, 2f)
        /** Header heights at those scales. */
        val heights = headerHeightsAt(scales = scales, rightPane = true)
        for (index in scales.indices) {
            assertEquals(
                "the unfolded track header is ${heights[index]} dp tall at text scale ${scales[index]}",
                TOP_BAR_MIN_HEIGHT_DP,
                heights[index],
                EDGE_SLACK_DP,
            )
        }
    }
}
