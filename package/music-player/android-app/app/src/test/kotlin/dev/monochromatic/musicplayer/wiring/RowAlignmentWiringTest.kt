// Wiring cases of the flush track rows beside the crease (D58, D110, D120, D130), rendered for real under Robolectric
// with native graphics: the pane title, the subfolder heading and the row text share one column, the row's box spans
// the pane, and the keyboard ring lies inside that box with its gap to the text.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `trackListPane`, the generated unfolded track header and the composition locals of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.LocalPaneStartClearance
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.LocalThemePalette
import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeader
import dev.monochromatic.musicplayer.generated.UnfoldedTrackHeaderState
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow
import dev.monochromatic.musicplayer.core.PaneClearance
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.core.rightPaneClearance
import dev.monochromatic.musicplayer.deckLabelAnswers
import dev.monochromatic.musicplayer.generatedScreenHost
import dev.monochromatic.musicplayer.paneClearanceProvider
import dev.monochromatic.musicplayer.trackListPane
import dev.monochromatic.musicplayer.theme.RoleSet
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.fromRgbInt
import dev.monochromatic.musicplayer.theme.ThemePalette
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of a 400 dp wide pane at one physical pixel per dp, so a pixel is a dp. */
private const val PANE_QUALIFIER = "w400dp-h800dp-mdpi"

/** Width of the pane in dp, from the qualifier above. */
private const val PANE_WIDTH_DP: Float = 400f

/** Slack in dp for two sizes that must be equal; layout rounds each edge to a pixel, and a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Title of the pane header, the invented folder whose tracks the pane lists. */
private const val PANE_TITLE = "Aster Vale"

/** Name of the invented subfolder heading, long enough to wrap across the pane so its end edge is the pane's. */
private const val LONG_HEADING = "Salt Garden with a very long invented name that wraps across the whole pane width"

/** Title of the invented long row, long enough to wrap across the pane so its end edge is the pane's. */
private const val LONG_ROW_TITLE = "A very long invented track title that goes on and on and wraps across the pane"

/** Library index of the playing row, the second row of the page. */
private const val PLAYING_INDEX: Int = 1001

/** Density of the Fold inner display at 390 dpi: 2.4375 physical pixels per dp, which sets the floor clearance. */
private const val INNER_DENSITY: Float = 2.4375f

/** Depth in dp of the two focus rings inside the box edge: the 2 dp near ring and the 1 dp outer ring. */
private const val RING_DEPTH_DP: Float = 3f

/** Least gap in dp from the ring's inner edge to the text (D120). */
private const val MIN_RING_TEXT_GAP_DP: Float = 8f

/** Width in dp of the playing row's accent bar, which matches the desktop's 4 px marker (D115). */
private const val PLAYING_BAR_WIDTH_DP: Float = 4f

/** Gap in dp between the playing row's accent bar and the start of its text. */
private const val PLAYING_BAR_TEXT_GAP_DP: Float = 8f

/** Text scale of the 200% text size case. */
private const val DOUBLE_TEXT_SCALE: Float = 2f

/** Minimum row height in dp that the 200% text case must exceed to show its row grew past one line. */
private const val ROW_HEIGHT_DP_FOR_GROWTH: Float = 48f

// What:     `class RowAlignmentWiringTest` groups the cases of the flush rows' box and text columns.
// Why:      The geometry rule is pure and tested on the JVM; these cases pin that the pane, the header and the rows
//           really use it, through the bounds and the pixels the screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("row alignment wiring", () => { /* cases rendered with a test renderer and read back as pixels */ });
// ```
/** Renders the right pane of the unfolded player with a pane clearance and asserts columns, fill and ring. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PANE_QUALIFIER)
class RowAlignmentWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()
    /** Font scale the content actually saw, for a failure message. */
    private var seenFontScale: Float = 0f

    /** Input mode manager of the composition, which the ring case switches to keyboard mode. */
    private lateinit var inputModes: InputModeManager

    /** Scheme with four loud roles, so a pixel names the layer that painted it. */
    private val scheme = lightColorScheme(
        primary = Color(0xFFFF0000),
        onPrimary = Color(0xFF0000FF),
        surface = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFF00FF00),
        onSurface = Color(0xFF000000),
    )
    /** Shared palette whose roles match [scheme], so the generated rows draw the same loud pixels. */
    private val palette: ThemePalette = ThemePalette(
        dark = testRoles(),
        light = testRoles(),
    )

    /** Loud role set the generated rows read from [palette]. */
    private fun testRoles(): RoleSet = RoleSet(
        canvas = Srgb8.fromRgbInt(0xFFFFFFFF.toInt()),
        deck = Srgb8.fromRgbInt(0xFFFFFFFF.toInt()),
        currentRow = Srgb8.fromRgbInt(0xFF00FF00.toInt()),
        surfaceHigh = Srgb8.fromRgbInt(0xFFFFFFFF.toInt()),
        onSurface = Srgb8.fromRgbInt(0xFF000000.toInt()),
        onSurfaceVariant = Srgb8.fromRgbInt(0xFF444444.toInt()),
        outline = Srgb8.fromRgbInt(0xFF000000.toInt()),
        outlineVariant = Srgb8.fromRgbInt(0xFF000000.toInt()),
        primary = Srgb8.fromRgbInt(0xFFFF0000.toInt()),
        onPrimary = Srgb8.fromRgbInt(0xFF0000FF.toInt()),
        secondaryContainer = Srgb8.fromRgbInt(0xFF00FF00.toInt()),
        secondaryContainerHovered = Srgb8.fromRgbInt(0xFF00FF00.toInt()),
        secondaryContainerPressed = Srgb8.fromRgbInt(0xFF00FF00.toInt()),
        onSecondaryContainer = Srgb8.fromRgbInt(0xFF000000.toInt()),
        matchFill = Srgb8.fromRgbInt(0xFFFFFFFF.toInt()),
        error = Srgb8.fromRgbInt(0xFFFF0000.toInt()),
        errorContainer = Srgb8.fromRgbInt(0xFFFF0000.toInt()),
        onErrorContainer = Srgb8.fromRgbInt(0xFF000000.toInt()),
    )

    /** Row model of the invented track [number], titled [title], with no supporting line. */
    private fun row(number: Int, title: String): TrackListEntry = TrackListEntry.RowEntry(
        TrackRowModel(
            indexInLibrary = libraryIndexOf(number),
            title = title,
            supportingLine = null,
            isCurrent = false,
        ),
    )

    /** Entries of the pane: two rows (the second plays), a long subfolder heading, a long row, and a last row. */
    private fun entries(): List<TrackListEntry> = listOf(
        row(0, titleOf(0)),
        row(1, titleOf(1)),
        TrackListEntry.HeaderEntry(name = LONG_HEADING, trackCount = 2),
        row(2, LONG_ROW_TITLE),
        row(3, titleOf(3)),
    )

    /** Draws the generated unfolded track header with [folderTitle] under the pane's clearance. */
    @Composable
    private fun paneHeader(folderTitle: String) {
        /** Room the pane title keeps from the pane's start edge beside a crease. */
        val startInsetDp: Float = LocalPaneStartClearance.current.value
        /** The generated right pane header's state, kept across redraws. */
        val state: UnfoldedTrackHeaderState = remember {
            UnfoldedTrackHeaderState().apply {
                this.folderTitle.value = folderTitle
                this.showTitle.value = folderTitle.isNotEmpty()
                this.showSearch.value = true
                this.startInset.value = startInsetDp
            }
        }
        /** Height of the header row, including any system inset and lying-fold strip. */
        val totalHeightDp: Float = state.height.value
        SideEffect {
            if (state.folderTitle.value != folderTitle) state.folderTitle.value = folderTitle
            if (state.showTitle.value != folderTitle.isNotEmpty()) state.showTitle.value = folderTitle.isNotEmpty()
            if (state.startInset.value != startInsetDp) state.startInset.value = startInsetDp
        }
        generatedScreenHost(fold = flatCrease()) {
            deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
            CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
                Box(modifier = Modifier.fillMaxWidth().height(totalHeightDp.dp)) {
                    UnfoldedTrackHeader(state, Modifier.fillMaxWidth().height(totalHeightDp.dp))
                }
            }
        }
    }

    /**
     * Shows the pane under [clearance] with [shownEntries] and the header, at [fontScale] and in [direction], and waits
     * for its first frames.
     */
    private fun show(
        clearance: PaneClearance,
        shownEntries: List<TrackListEntry> = entries(),
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
    ) {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            MaterialTheme(colorScheme = scheme) {
                CompositionLocalProvider(
                    LocalPlayingIndex provides PLAYING_INDEX,
                    LocalThemePalette provides palette,
                    LocalDensity provides Density(LocalDensity.current.density, fontScale),
                    LocalLayoutDirection provides direction,
                ) {
                    seenFontScale = LocalDensity.current.fontScale
                    paneClearanceProvider(clearance = clearance) {
                        Column(modifier = Modifier.fillMaxSize()) {
                            paneHeader(folderTitle = PANE_TITLE)
                            trackListPane(
                                entries = shownEntries,
                                onPlay = { },
                                onOpenMenu = null,
                                modifier = Modifier.weight(1f),
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Layout result the drawn row title [text] reports, for a failure message. */
    private fun layoutOf(text: String): TextLayoutResult =
        composeTestRule.drawnTextLayout("title-text", text)

    /** Bounds in the root of the drawn text [text], read from its Slint id inside the row or heading. */
    private fun textBounds(text: String): DpRect = when {
        text == "1 track" -> composeTestRule.boundsInDp(composeTestRule.drawnTextNode("header-count"))
        text == LONG_HEADING -> composeTestRule.boundsInDp(composeTestRule.drawnTextNode("header-text"))
        composeTestRule.rowsTitled(text) > 0 ->
            composeTestRule.boundsInDp(composeTestRule.drawnTextNode("title-text", text))
        // A pane title draws its name cut in the middle where it must, and speaks it whole (D226).
        else -> composeTestRule.onNode(hasText(text) or hasContentDescription(text), useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
    }

    /** The clickable row that holds [title], whose bounds are the row's box. */
    private fun rowBox(title: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasClickAction().and(rowNamed(title)))

    /** Moves keyboard focus into the list, which starts the ring on the playing row. */
    private fun focusListByKeyboard() {
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasScrollAction()).requestFocus()
        composeTestRule.waitForIdle()
    }

    /**
     * Asserts the title bar, the subfolder heading and the row text start at one x, which is the pane's text inset
     * for [clearance], and that every row's box starts at the pane edge.
     */
    private fun assertOneStartColumn(clearance: PaneClearance) {
        show(clearance)
        /** Start of the text for this clearance: the larger of the ordinary 16 dp and the clearance. */
        val column: Float = maxOf(16f, clearance.startDp)
        assertEquals("title bar", column, textBounds(PANE_TITLE).left.value, EDGE_SLACK_DP)
        assertEquals("subfolder heading", column, textBounds(LONG_HEADING).left.value, EDGE_SLACK_DP)
        assertEquals("row title", column, textBounds(titleOf(0)).left.value, EDGE_SLACK_DP)
        assertEquals("playing row title", column, textBounds(titleOf(1)).left.value, EDGE_SLACK_DP)
        assertEquals("row after the heading", column, textBounds(titleOf(3)).left.value, EDGE_SLACK_DP)
        assertEquals("row box start", 0f, rowBox(titleOf(1)).getUnclippedBoundsInRoot().left.value, EDGE_SLACK_DP)
    }

    /** Asserts the row text ends where the heading text ends and every row's box ends at the pane edge. */
    private fun assertOneEndColumn(clearance: PaneClearance) {
        show(clearance)
        /** End of the text for this clearance: the pane width less the larger of 16 dp and the clearance. */
        val columnEnd: Float = PANE_WIDTH_DP - maxOf(16f, clearance.endDp)
        assertEquals("subfolder heading", columnEnd, textBounds(LONG_HEADING).right.value, EDGE_SLACK_DP)
        assertEquals("long row title", columnEnd, textBounds(LONG_ROW_TITLE).right.value, EDGE_SLACK_DP)
        assertEquals(
            "row box end",
            PANE_WIDTH_DP,
            rowBox(titleOf(1)).getUnclippedBoundsInRoot().right.value,
            EDGE_SLACK_DP,
        )
    }

    /** Vertical middle of the playing row in root pixels, which are dp at this density. */
    private fun playingRowMiddle(): Int {
        /** Bounds of the playing row's box in the root. */
        val bounds: DpRect = rowBox(titleOf(1)).getUnclippedBoundsInRoot()
        return ((bounds.top.value + bounds.bottom.value) / 2f).toInt()
    }

    /** ARGB of the root pixel at ([x], [y]), counted from the pane's own edge, so a box that starts late shows. */
    private fun rootPixel(x: Int, y: Int): Int =
        composeTestRule.onRoot().captureToImage().toPixelMap()[x, y].toArgb()

    /** Whole drawn root of the pane, so a case can read many pixels from one frame. */
    private fun rootPixels(): PixelMap = composeTestRule.onRoot().captureToImage().toPixelMap()

    /** Columns of [pixels] in row [y] left of [limit] that carry the accent color. */
    private fun primaryColumns(pixels: PixelMap, y: Int, limit: Int): List<Int> =
        (0 until limit).filter { x -> pixels[x, y].toArgb() == scheme.primary.toArgb() }

    /** Columns of the playing row's accent bar at [y], asserted to be 4 dp wide and 8 dp left of its text. */
    private fun assertBarBesideTitle(pixels: PixelMap, y: Int, titleLeft: Float): List<Int> {
        /** Columns between the pane edge and the title that carry the accent color. */
        val columns: List<Int> = primaryColumns(pixels, y, titleLeft.toInt())
        assertEquals("bar width", PLAYING_BAR_WIDTH_DP, columns.size.toFloat(), 1f)
        assertTrue("bar columns form one run: $columns", columns.last() - columns.first() + 1 == columns.size)
        /** Right edge of the bar in root pixels, one past its last accent column. */
        val right: Float = columns.last() + 1f
        assertEquals("bar gap to title", PLAYING_BAR_TEXT_GAP_DP, titleLeft - right, 1f)
        return columns
    }

    // What:     `coverRowsKeepTheOrdinaryColumn` checks the display without a crease.
    // Why:      With no clearance the title bar, the heading and the rows all start at 16 dp, as committed; the case
    //           passes before the change and guards that the cover stays as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("cover columns", () => { expectOneColumn({ start: 0, end: 0 }, 16); });
    // ```
    /** Without a crease the three texts start at 16 dp and the box starts at the pane's start. */
    @Test(timeout = CASE_LIMIT_MS)
    fun coverRowsKeepTheOrdinaryColumn() {
        assertOneStartColumn(PaneClearance(startDp = 0f, endDp = 0f))
    }

    // What:     `coverRowsKeepTheOrdinaryEndColumn` checks the end side of the display without a crease.
    // Why:      The heading and the rows end 16 dp before the pane's end and the box reaches it, as committed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("cover end columns", () => { expectOneEndColumn({ start: 0, end: 0 }); });
    // ```
    /** Without a crease the texts end 16 dp before the pane's end. */
    @Test(timeout = CASE_LIMIT_MS)
    fun coverRowsKeepTheOrdinaryEndColumn() {
        assertOneEndColumn(PaneClearance(startDp = 0f, endDp = 0f))
    }

    // What:     `innerRightPaneRowsShareTheHeadingColumn` checks the pane right of the crease at the floor clearance.
    // Why:      The clearance there is 22.64 dp at the inner display's density; the title bar and the heading start
    //           there, and the row text must too, where it used to start 11 dp later (D130).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("inner right pane columns", () => { expectOneColumn(rightPaneClearance(0, 2.4375), 22.64); });
    // ```
    /** With the floor clearance of the inner display the row text starts at the title's x. */
    @Test(timeout = CASE_LIMIT_MS)
    fun innerRightPaneRowsShareTheHeadingColumn() {
        assertOneStartColumn(rightPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY))
    }

    // What:     `aClearanceBelowTheOrdinaryInsetKeepsTheOrdinaryColumn` checks a clearance of 10 dp.
    // Why:      The heading keeps its 16 dp; the old row rule put the text 11 dp after the clearance, at 21 dp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("small clearance columns", () => { expectOneColumn({ start: 10, end: 0 }, 16); });
    // ```
    /** A 10 dp clearance leaves every start at 16 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aClearanceBelowTheOrdinaryInsetKeepsTheOrdinaryColumn() {
        assertOneStartColumn(PaneClearance(startDp = 10f, endDp = 0f))
    }

    // What:     `aWideCreaseRowsShareTheHeadingColumn` checks a clearance of 60 dp.
    // Why:      A crease wider than the floor moves the heading further; the rows must follow it exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("wide crease columns", () => { expectOneColumn({ start: 60, end: 0 }, 60); });
    // ```
    /** A 60 dp clearance puts the title bar, the heading and the row text at 60 dp. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aWideCreaseRowsShareTheHeadingColumn() {
        assertOneStartColumn(PaneClearance(startDp = 60f, endDp = 0f))
    }

    // What:     `leftPaneRowsEndAtTheHeadingColumn` checks the end side, the pane left of the crease.
    // Why:      The end clearance is 22.64 dp there; heading and row text end at the same x, and the box reaches the
    //           pane's end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("left pane end column", () => { expectOneEndColumn(leftPaneClearance(0, 2.4375)); });
    // ```
    /** With the floor clearance at the end, the long heading and the long row end 22.64 dp before the pane's end. */
    @Test(timeout = CASE_LIMIT_MS)
    fun leftPaneRowsEndAtTheHeadingColumn() {
        assertOneEndColumn(leftPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY))
    }

    // What:     `theCurrentRowFillReachesThePaneEdgeBesideTheCrease` checks the fill by pixels.
    // Why:      A fill is not text, so the crease does not move it (D130); the playing row's fill starts at pane
    //           pixel 0 whatever the clearance, as on the cover.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("fill at the edge", () => { expect(pixel(playingRow, 0, mid)).toBe(fillColor); });
    // ```
    /** With the floor clearance the first pixels of the playing row, counted from the pane edge, are the fill color. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCurrentRowFillReachesThePaneEdgeBesideTheCrease() {
        show(rightPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY))
        /** Vertical middle of the playing row. */
        val middle: Int = playingRowMiddle()
        assertEquals("first pixel", scheme.surfaceContainerLow.toArgb(), rootPixel(0, middle))
        assertEquals("just before the clearance", scheme.surfaceContainerLow.toArgb(), rootPixel(20, middle))
    }

    // What:     `theSubfolderHeadingCountKeepsTheLeastRoomAboveThePlayingRow` checks the gap below a subfolder
    //           heading's count line before the playing row's fill.
    // Why:      With no room below the count the playing row's fill nearly touches the text; the brief asks for the
    //           smallest room of 4 to 8 dp, the same number on both apps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("subfolder heading room below", () => {
    //   show([row(0), header("Salt Garden", 1), row(1)], playing = 1001);
    //   const gap = rowBox("Track 01").top - countText("1 track").bottom;
    //   expect(gap).toBeGreaterThanOrEqual(4 - slack);
    //   expect(gap).toBeLessThanOrEqual(8 + slack);
    //   expect(Math.abs(gap - 4)).toBeLessThanOrEqual(slack);
    // });
    // ```
    /** A subfolder heading's count line keeps 4 dp, the smallest room of the 4 to 8 dp range, above the playing row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSubfolderHeadingCountKeepsTheLeastRoomAboveThePlayingRow() {
        /** Least room in dp the brief allows below a subfolder heading's count line. */
        val leastRoomDp: Float = 4f
        /** Most room in dp the brief allows below a subfolder heading's count line. */
        val mostRoomDp: Float = 8f
        /** A page whose playing row sits directly under the subfolder heading. */
        val shown: List<TrackListEntry> = listOf(
            row(0, titleOf(0)),
            TrackListEntry.HeaderEntry(name = "Salt Garden", trackCount = 1),
            row(1, titleOf(1)),
        )
        show(clearance = PaneClearance(startDp = 0f, endDp = 0f), shownEntries = shown)
        /** Bounds of the heading's count line. */
        val countBounds: DpRect = textBounds("1 track")
        /** Bounds of the playing row's box, whose fill begins at its top edge. */
        val playingBounds: DpRect = rowBox(titleOf(1)).getUnclippedBoundsInRoot()
        /** Space in dp between the count line's bottom and the top of the playing row. */
        val gapDp: Float = playingBounds.top.value - countBounds.bottom.value
        assertTrue(
            "space below the subfolder heading's count is $gapDp dp, outside $leastRoomDp to $mostRoomDp dp",
            gapDp >= leastRoomDp - EDGE_SLACK_DP && gapDp <= mostRoomDp + EDGE_SLACK_DP,
        )
        assertEquals("the smallest room of the range", leastRoomDp, gapDp, EDGE_SLACK_DP)
    }

    // What:     `theKeyboardRingLiesInsideTheBoxAndKeepsItsGapToTheText` checks the ring by pixels and bounds.
    // Why:      D120 draws the ring just inside the box edge; with the box at the pane edge the ring is at pixel 0,
    //           and the text, at the heading column, keeps at least 8 dp from the ring's inner edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("ring inside the box", () => {
    //   expect(pixel(0)).toBe(onPrimary);
    //   expect(textLeft - 3).toBeGreaterThan(8);
    // });
    // ```
    /** After Tab-like keyboard focus the first pixel is the outer ring, then the near ring, then the fill. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theKeyboardRingLiesInsideTheBoxAndKeepsItsGapToTheText() {
        show(rightPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY))
        focusListByKeyboard()
        /** Vertical middle of the playing row. */
        val middle: Int = playingRowMiddle()
        assertEquals("outer ring at the edge", scheme.onPrimary.toArgb(), rootPixel(0, middle))
        assertEquals("near ring just inside", scheme.primary.toArgb(), rootPixel(1, middle))
        assertEquals("near ring, second pixel", scheme.primary.toArgb(), rootPixel(2, middle))
        assertEquals("fill inside the rings", scheme.surfaceContainerLow.toArgb(), rootPixel(3, middle))
        /** Distance from the ring's inner edge (3 dp) to the start of the title. */
        val gap: Float = textBounds(titleOf(1)).left.value - RING_DEPTH_DP
        assertTrue("gap from ring to text is $gap dp", gap >= MIN_RING_TEXT_GAP_DP)
    }

    // What:     `thePlayingRowCarriesAFourDpAccentBarBesideItsTitle` checks the bar the desktop has (D115).
    // Why:      The fill and the bold title stood alone on Android; the bar adds the third mark that does not
    //           depend on the script of the title and runs through the whole row height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("playing row bar", () => { expect(primaryColumns(rowMiddle)).toEqual([4, 5, 6, 7]); });
    // ```
    /** The playing row draws a 4 dp accent bar 8 dp left of its title, through the whole row height. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayingRowCarriesAFourDpAccentBarBesideItsTitle() {
        show(PaneClearance(startDp = 0f, endDp = 0f))
        /** Start of the playing row's title, which the bar must not move. */
        val titleLeft: Float = textBounds(titleOf(1)).left.value
        assertEquals("title column", 16f, titleLeft, EDGE_SLACK_DP)
        /** One drawn frame of the pane. */
        val pixels: PixelMap = rootPixels()
        /** Columns of the bar across the row's vertical middle. */
        val columns: List<Int> = assertBarBesideTitle(pixels, playingRowMiddle(), titleLeft)
        /** Bounds of the playing row's box in the root. */
        val bounds: DpRect = rowBox(titleOf(1)).getUnclippedBoundsInRoot()
        assertEquals(
            "bar top pixel",
            scheme.primary.toArgb(),
            pixels[columns.first(), bounds.top.value.toInt() + 1].toArgb(),
        )
        assertEquals(
            "bar bottom pixel",
            scheme.primary.toArgb(),
            pixels[columns.first(), bounds.bottom.value.toInt() - 1].toArgb(),
        )
    }

    // What:     `theBarStaysClearOfTheTitleBesideTheCrease` checks the bar beside the fold and its gap to the text.
    // Why:      The crease moves the text column, so the bar must follow the text and stay clear of it; D130 lets a
    //           mark that is not text stand in the crease strip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("bar beside the crease", () => { expect(textLeft - barRight).toBe(8); });
    // ```
    /** With the floor clearance of the inner display the bar stays 8 dp left of the moved title. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theBarStaysClearOfTheTitleBesideTheCrease() {
        /** Clearance of the right pane at the inner display's floor. */
        val clearance: PaneClearance = rightPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY)
        show(clearance)
        /** Start of the playing row's title at the heading column. */
        val titleLeft: Float = textBounds(titleOf(1)).left.value
        assertEquals("title column beside the crease", maxOf(16f, clearance.startDp), titleLeft, EDGE_SLACK_DP)
        assertBarBesideTitle(rootPixels(), playingRowMiddle(), titleLeft)
    }

    // What:     `theBarStaysClearOfTheTitleAtDoubleTextSize` checks the bar and the title at 200% text.
    // Why:      The title grows taller and taller rows must still keep the bar 8 dp left of the text without the bar
    //           moving the text off its column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("bar at 200% text", () => { expect(titleLeft).toBe(16); expect(bar.right).toBe(8); });
    // ```
    /** At 200% text the title keeps its column and the bar remains 4 dp wide, 8 dp left of it, and full height. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theBarStaysClearOfTheTitleAtDoubleTextSize() {
        show(PaneClearance(startDp = 0f, endDp = 0f), fontScale = DOUBLE_TEXT_SCALE)
        /** Start of the playing row's title, which the bar must not move. */
        val titleLeft: Float = textBounds(titleOf(1)).left.value
        assertEquals("title column at 200% text", 16f, titleLeft, EDGE_SLACK_DP)
        /** One drawn frame of the pane. */
        val pixels: PixelMap = rootPixels()
        /** Columns of the bar at the row's vertical middle. */
        val columns: List<Int> = assertBarBesideTitle(pixels, playingRowMiddle(), titleLeft)
        /** Bounds of the taller playing row in the root. */
        val bounds: DpRect = rowBox(titleOf(1)).getUnclippedBoundsInRoot()
        assertTrue(
            "row grows at 200% text: seen $seenFontScale height ${bounds.bottom.value - bounds.top.value}, title ${textBounds(titleOf(1)).bottom.value - textBounds(titleOf(1)).top.value}, style ${layoutOf(titleOf(1)).layoutInput.style}, layoutDensity ${layoutOf(titleOf(1)).layoutInput.density}, size ${layoutOf(titleOf(1)).size}, lines ${layoutOf(titleOf(1)).lineCount}",
            bounds.bottom.value - bounds.top.value > ROW_HEIGHT_DP_FOR_GROWTH,
        )
        assertEquals(
            "bar top pixel at 200% text",
            scheme.primary.toArgb(),
            pixels[columns.first(), bounds.top.value.toInt() + 1].toArgb(),
        )
        assertEquals(
            "bar bottom pixel at 200% text",
            scheme.primary.toArgb(),
            pixels[columns.first(), bounds.bottom.value.toInt() - 1].toArgb(),
        )
    }

    // What:     `theBarStandsAtTheStartOfTheTextInARightToLeftLanguage` lays the pane out from right to left.
    // Why:      The bar is drawn in pixels counted from the left, so it has to change sides with the text by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("bar in Arabic", () => { expect(bar.left - title.right).toBe(8); });
    // ```
    /** In a right-to-left language the bar stands at the right, 8 dp beside the start of the title. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theBarStandsAtTheStartOfTheTextInARightToLeftLanguage() {
        show(PaneClearance(startDp = 0f, endDp = 0f), direction = LayoutDirection.Rtl)
        /** Right edge of the playing row's title, where its text starts in this direction. */
        val titleRight: Float = textBounds(titleOf(1)).right.value
        /** One drawn frame of the pane. */
        val pixels: PixelMap = rootPixels()
        /** Pixel row through the middle of the playing row. */
        val middle: Int = playingRowMiddle()
        /** Every column of that pixel row in the accent color. */
        val columns: List<Int> = (0 until pixels.width).filter { x ->
            pixels[x, middle].toArgb() == scheme.primary.toArgb()
        }
        assertEquals("width of the bar", 4, columns.size)
        assertEquals("gap between title and bar", 8f, columns.first() - titleRight, EDGE_SLACK_DP)
    }

    // What:     `onlyThePlayingRowCarriesTheBar` checks that no other row and no subfolder heading draws the bar.
    // Why:      The bar marks the playing row alone (D115), and D36 keeps the headings plain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no bar elsewhere", () => { expect(otherBarColumns.length).toBe(0); expect(headingBarColumns.length).toBe(0); });
    // ```
    /** The row above the playing row and the subfolder heading carry no accent pixels where the bar sits. */
    @Test(timeout = CASE_LIMIT_MS)
    fun onlyThePlayingRowCarriesTheBar() {
        show(PaneClearance(startDp = 0f, endDp = 0f))
        /** One drawn frame of the pane. */
        val pixels: PixelMap = rootPixels()
        /** Columns of the playing row's bar, read from the middle of the current row. */
        val barColumns: List<Int> = assertBarBesideTitle(
            pixels,
            playingRowMiddle(),
            textBounds(titleOf(1)).left.value,
        )
        /** Bounds of an ordinary row above the playing one. */
        val other: DpRect = rowBox(titleOf(0)).getUnclippedBoundsInRoot()
        /** Bounds of the subfolder heading below the rows. */
        val heading: DpRect = textBounds(LONG_HEADING)
        for (y in other.top.value.toInt() + 1 until other.bottom.value.toInt() - 1) {
            for (x in barColumns) {
                assertTrue(
                    "ordinary row pixel at ($x, $y) is not the accent",
                    pixels[x, y].toArgb() != scheme.primary.toArgb(),
                )
            }
        }
        for (y in heading.top.value.toInt() + 1 until heading.bottom.value.toInt() - 1) {
            for (x in barColumns) {
                assertTrue(
                    "heading pixel at ($x, $y) is not the accent",
                    pixels[x, y].toArgb() != scheme.primary.toArgb(),
                )
            }
        }
    }
}
