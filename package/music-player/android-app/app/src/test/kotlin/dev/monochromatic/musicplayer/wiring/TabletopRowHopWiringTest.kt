// Wiring cases of E3's row hop, rendered for real under Robolectric with native graphics: the row whose text the hinge
// band would cut is drawn just below the band with its own box, fill, ring and tap target, the rows after it follow by
// the same distance, no two boxes overlap, a band that touches no text moves nothing, and the deck and folder picker
// move whole groups or cells.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `trackListPane`, `playerContent` and the module's internal composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Imports from `androidx.compose` bring in the theme, the runtime state, the modifier and the dp units.
// Why:      Each case paints a known background, hands the surface a band and reads the bounds and pixels back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, lightColorScheme } from "material3";
// import { mutableStateOf } from "compose/runtime";
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.unit.DpRect
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.FALLBACK_BASELINE_PALETTE
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.toComposeColor
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailScript
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.trackListPane
import kotlin.math.roundToInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val PANE_QUALIFIER: String = "w400dp-h800dp-mdpi"` sizes the surface the cases render.
// Why:      At one physical pixel per dp a band's pixels are the dp the case read from a node, so no conversion hides a
//           mistake between the two.
//
// In TS you'd write (pseudocode):
// ```ts
// const PANE_QUALIFIER = "w400dp-h800dp-mdpi";
// ```
/** Device qualifiers of the rendered surface: 400 dp wide, 800 dp tall, one physical pixel per dp. */
private const val PANE_QUALIFIER = "w400dp-h800dp-mdpi"

// What:     `private const val HOP_FLOOR_PX: Int = 110` is the crease floor the player screen widens a band by.
// Why:      The screen widens every band it is handed to the project's physical floor (E2, D110), so a case that places
//           a band must know the least band the hop acts on, or it would read the floor's effect as a defect.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOP_FLOOR_PX = 110;
// ```
/** Total height in pixels of the band the text keeps out of, which is the crease floor of D110. */
private const val HOP_FLOOR_PX: Int = 110

// What:     `private const val PAGE_ROW_COUNT: Int = 40` is how many rows the scrolled case's page holds.
// Why:      The page must be longer than the pane, so the case scrolls rows across the band instead of fitting them.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_ROW_COUNT = 40;
// ```
/** Rows of the long page the scrolling case draws, which is more than the pane shows at once. */
private const val PAGE_ROW_COUNT: Int = 40

// What:     `private const val INVENTED_FOLDER: String = "Album"` names an invented folder of the picker.
// Why:      The picker opens on it, and no name here comes from a real library.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_FOLDER = "Album";
// ```
/** Name of the invented folder the picker opens on. */
private const val INVENTED_FOLDER = "Album"

/** Name of a second invented folder, which only the picker's grid carries, so a case can find it by its text. */
private const val INVENTED_OTHER_FOLDER = "Archive Corner"

// What:     `private const val INVENTED_DECK_TITLE: String = "Playing Now"` names the track the deck shows.
// Why:      The deck's heading carries the playing track's title, which the track list also carries; a case that finds
//           a text by its words needs one only the deck paints.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_DECK_TITLE = "Playing Now";
// ```
/** Title of the invented track the deck shows, which no track row carries, so a case finds the deck by it. */
private const val INVENTED_DECK_TITLE = "Playing Now"

/** Renders the real text surfaces with a tabletop hinge band and reads the bounds and pixels back. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PANE_QUALIFIER)
class TabletopRowHopWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Scheme with two loud roles, so a pixel says whether it is glyph ink or the canvas behind the surface. */
    private val scheme = lightColorScheme(
        primary = Color(0xFFFF0000),
        onPrimary = Color(0xFF0000FF),
        surface = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFF00FF00),
        onSurface = Color(0xFF000000),
    )

    // What:     `private fun show(entries, band, playingIndex)` draws the pane with a state the case can change.
    // Why:      A band's pixels come from text the pane has already laid out, so a case measures first and hands the
    //           band over afterwards, which needs the band to be state the content reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const show = (entries, band, playingIndex) => render(<Pane entries={entries} band={band.value} />);
    // ```
    /** Draws [entries] in the real pane under [band], with [playingIndex] as the playing track's library index. */
    private fun show(entries: List<TrackListEntry>, band: MutableState<TabletopBand?>, playingIndex: Int? = null) {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = scheme) {
                CompositionLocalProvider(
                    LocalTabletopBand provides band.value,
                    LocalPlayingIndex provides playingIndex,
                ) {
                    trackListPane(
                        entries = entries,
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize().background(color = scheme.surface),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Hands the surface [band] after it has laid its content out, and waits for the frames that follow to compose. */
    private fun handOver(band: MutableState<TabletopBand?>, next: TabletopBand?) {
        composeTestRule.runOnIdle { band.value = next }
        composeTestRule.waitForIdle()
    }

    /** Bounds in the root of the text [text], read from the drawn title under a row or the unmerged tree. */
    private fun textBounds(text: String): DpRect =
        if (composeTestRule.rowsTitled(text) > 0) {
            composeTestRule.boundsInDp(composeTestRule.drawnTextNode("title-text", text))
        } else {
            composeTestRule.onNode(hasText(text), useUnmergedTree = true).getUnclippedBoundsInRoot()
        }

    /** The clickable row that holds [title], whose bounds are the row's box and its tap target. */
    private fun rowBox(title: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasClickAction().and(rowNamed(title)))

    /** The bounds in the root of the row whose title is [title]: its box, which is also its tap target. */
    private fun rowBounds(title: String): DpRect = rowBox(title).getUnclippedBoundsInRoot()

    /** The band covering exactly the text [text], in the root's pixels. */
    private fun bandOver(text: String): TabletopBand {
        /** Bounds of that text in the root. */
        val bounds: DpRect = textBounds(text = text)
        return TabletopBand(topPx = bounds.top.value.roundToInt(), bottomPx = bounds.bottom.value.roundToInt())
    }

    // What:     `private fun firstTitleTouching(band)` finds the first row whose title the band would cut.
    // Why:      A band the floor's height covers more than one 48 dp row on this density, and the strip is inserted
    //           before the first row it must move, so a case has to name that row rather than guess one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstTitleTouching = (band) =>
    //   titles.find((t) => boundsOf(t).bottom > band.top && boundsOf(t).top < band.bottom);
    // ```
    /** Title of the first row of the rendered page whose title box the band would cut. */
    private fun firstTitleTouching(band: TabletopBand): String =
        titleOf((0 until 5).first { track -> textBounds(titleOf(track)).let { bounds ->
            bounds.bottom.value.roundToInt() > band.topPx && bounds.top.value.roundToInt() < band.bottomPx
        } })

    /** The band a surface widens [band] to: the same band widened to the crease floor around its centre (D110). */
    private fun dodged(band: TabletopBand): TabletopBand {
        /** Middle of the band, which the floor is shared around. */
        val centre: Int = (band.topPx + band.bottomPx) / 2
        /** Half of the taller of the floor and the band's own height. */
        val half: Int = maxOf(HOP_FLOOR_PX, band.bottomPx - band.topPx) / 2
        return TabletopBand(topPx = centre - half, bottomPx = centre + half)
    }

    /** The root as a pixel map, from which the cases count the pixels a glyph painted. */
    private fun rootPixels(): PixelMap = composeTestRule.onRoot().captureToImage().toPixelMap()

    /** Count of pixels inside [band] whose color is none of [backgrounds], read from [pixels]. */
    private fun inkIn(pixels: PixelMap, band: TabletopBand, backgrounds: Set<Int>): Int {
        /** Running count of the pixels the band holds that are not a background. */
        var ink = 0
        for (y in band.topPx until band.bottomPx) {
            for (x in 0 until pixels.width) {
                if (!backgrounds.contains(pixels[x, y].toArgb())) {
                    ink += 1
                }
            }
        }
        return ink
    }

    /** Count of pixels inside [band] whose color is none of [backgrounds], read from this frame. */
    private fun inkIn(band: TabletopBand, backgrounds: Set<Int>): Int =
        inkIn(pixels = rootPixels(), band = band, backgrounds = backgrounds)

    // What:     `private fun textIn(pixels, band, colors)` counts the band's pixels painted in a text color.
    // Why:      The deck and the folder picker paint fills that are not glyphs (a slider's thumb, a segment's ground, a
    //           selection bar), so a surface whose band holds those is read by the text's own colors instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textIn = (pixels, band, colors) => count(pixels in band whose color is one of colors);
    // ```
    /** Count of pixels inside [band] painted in one of [colors], which are the colors a glyph can carry. */
    private fun textIn(pixels: PixelMap, band: TabletopBand, colors: Set<Int>): Int {
        /** Running count of the band's pixels painted in a text color. */
        var text = 0
        for (y in band.topPx until band.bottomPx) {
            for (x in 0 until pixels.width) {
                if (colors.contains(pixels[x, y].toArgb())) {
                    text += 1
                }
            }
        }
        return text
    }

    /** Colors a glyph carries in the case's scheme: the on-surface ink and the muted ink under it. */
    private val textColors: Set<Int>
        get() = setOf(scheme.onSurface.toArgb(), scheme.onSurfaceVariant.toArgb())

    /** Colors the generated deck's text carries from the shared fallback palette. */
    private val generatedTextColors: Set<Int>
        get() = setOf(
            FALLBACK_BASELINE_PALETTE.light.onSurface.toComposeColor().toArgb(),
            FALLBACK_BASELINE_PALETTE.light.onSurfaceVariant.toComposeColor().toArgb(),
        )

    // What:     `theRowTheBandCutsIsDrawnBelowItWithItsOwnTapTarget` is E3's own case.
    // Why:      The earlier rule moved only the drawn text, so a title sat inside its neighbour's row and a tap on the
    //           words hit the other row. The case pins what fixes it: the first row whose title the band would cut
    //           comes to rest with that title on the band's bottom edge, its box carries its own title and its own tap
    //           target, and no glyph is left inside the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the crossing row hops whole", () => {
    //   render(flatPage(5)); const crossing = firstRowTouching(cut); handOver(cut);
    //   const after = rowBounds(crossing); expect(titleTop(crossing)).toBe(cut.bottom);
    //   expect(title inside after).toBe(true); expect(inkIn(cut)).toBe(0);
    // });
    // ```
    /** The first row whose title the band would cut rests with that title on the band's bottom edge. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowTheBandCutsIsDrawnBelowItWithItsOwnTapTarget() {
        /** Band the case hands the pane after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** The band covering the third row's title, widened to the floor as a like surface widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(2)))
        /** The first row whose title the band would cut, which is what the strip has to bring below the band. */
        val crossing: String = firstTitleTouching(cut)
        /** Pixels the band holds before it is handed over, which must be more than none. */
        val inkBefore: Int = inkIn(cut, setOf(scheme.surface.toArgb()))
        assertTrue("control: the band holds $inkBefore ink pixels before it arrives", inkBefore > 0)
        handOver(band = band, next = cut)
        /** The crossing row's title after the band arrived, which must rest on the band's bottom edge. */
        val title: DpRect = textBounds(text = crossing)
        assertEquals("the crossing title rests on the band's bottom edge", cut.bottomPx.toFloat(), title.top.value)
        /** The crossing row's box after the band arrived, which carries that title and its tap target. */
        val box: DpRect = rowBounds(title = crossing)
        assertTrue("the row's box is above its own title", box.top.value <= title.top.value)
        assertTrue("the title is inside the row's own box", title.bottom.value <= box.bottom.value)
        assertEquals("no glyph inside the band", 0, inkIn(cut, setOf(scheme.surface.toArgb())))
    }

    // What:     `theRowsAfterTheCrossingOneFollowByTheSameDistance` is what keeps the list continuous and unoverlapped.
    // Why:      A row that moved less would overlap its neighbour's box, and one that moved more would open a second
    //           gap. The case measures every row's box before and after the band and compares the two distances.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the tail follows", () => { const before = boxes(); handOver(band);
    //   const after = boxes(); for (i < crossing) expect(after == before);
    //   expect(after[i] - before[i]).toBe(same) for i >= crossing; expect(no pair overlaps); });
    // ```
    /** Every row before the crossing row stays, every row from it on moves by one distance, no two boxes overlap. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowsAfterTheCrossingOneFollowByTheSameDistance() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** The band covering the third row's title, widened to the floor as a like surface widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(2)))
        /** Title of the first row whose title the band would cut. */
        val crossing: String = firstTitleTouching(cut)
        /** Index of that row among the page's rows, which is where the tail starts moving. */
        val crossingAt: Int = (0 until 5).first { track -> titleOf(track) == crossing }
        /** Every row's box before the band arrives. */
        val before: List<DpRect> = (0 until 5).map { track -> rowBounds(titleOf(track)) }
        handOver(band = band, next = cut)
        /** Every row's box after the band arrived. */
        val after: List<DpRect> = (0 until 5).map { track -> rowBounds(titleOf(track)) }
        /** How far the crossing row moved, which is the strip's height. */
        val stripPx: Float = after[crossingAt].top.value - before[crossingAt].top.value
        assertTrue("the crossing row moved down", stripPx > 0f)
        for (track in 0 until crossingAt) {
            assertEquals(
                "row $track moved although it is above the band",
                before[track].top.value,
                after[track].top.value,
            )
        }
        for (track in crossingAt until 5) {
            assertEquals(
                "row $track did not follow the crossing row by the same distance",
                stripPx,
                after[track].top.value - before[track].top.value,
            )
        }
        for (track in 0 until 4) {
            assertTrue(
                "rows $track and ${track + 1} overlap after the hop",
                after[track].bottom.value <= after[track + 1].top.value + 1f,
            )
        }
    }

    // What:     `aBandBetweenTwoRowsMovesNothing` checks the rule's other half, and the opened posture with it.
    // Why:      A band that falls in the gap between two rows touches no glyph, so the frame must come back unchanged;
    //           that is the same code path a flat, opened device takes, where the band is null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a band between rows", () => { render(flatPage(5)); const before = boxes();
    //   handOver(gapBand); expect(boxes()).toEqual(before); });
    // ```
    /** A band in the gap between two rows' text leaves every box where it was, and a flat window does too. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aBandBetweenTwoRowsMovesNothing() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** Every row's box before the band arrives. */
        val before: List<DpRect> = (0 until 5).map { track -> rowBounds(titleOf(track)) }
        /** Bottom edge of the first row's text, which is where the gap above the second row's text begins. */
        val gapStart: Int = textBounds(titleOf(0)).bottom.value.roundToInt()
        /** Top edge of the second row's text, which is where that gap ends. */
        val gapEnd: Int = textBounds(titleOf(1)).top.value.roundToInt()
        assertTrue("the case needs a gap between two rows' text", gapEnd > gapStart)
        handOver(band = band, next = TabletopBand(topPx = gapStart, bottomPx = gapEnd))
        /** Every row's box after the band arrived. */
        val after: List<DpRect> = (0 until 5).map { track -> rowBounds(titleOf(track)) }
        assertEquals("a band between two rows' text moved a row", before, after)
        handOver(band = band, next = null)
        assertEquals("a flat window moved a row", before, (0 until 5).map { track -> rowBounds(titleOf(track)) })
    }

    // What:     `thePlayingRowsFillMovesWithItsRow` keeps D130 beside the new rule.
    // Why:      The row moves whole, so its fill, its state layers and its ring go with its text instead of staying on
    //           the hinge under a text that left; a rule that moved only the text would leave a filled box on the band.
    //           The case reads the fill at the row's new place and finds the band empty of everything but canvas.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the fill moves", () => {
    //   render(flatPage(5), { playing: indexOf(2) }); handOver(bandOver(titleOf(2)));
    //   expect(pixel(0, rowTop + 4)).toBe(fill); expect(inkIn(band) with fill as ink).toBe(0);
    // });
    // ```
    /** The playing row's fill is drawn with the row below the band, and the band holds nothing but canvas. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayingRowsFillMovesWithItsRow() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band, playingIndex = libraryIndexOf(2))
        /** The band covering the playing row's title, widened to the floor as a like surface widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(2)))
        handOver(band = band, next = cut)
        /** The playing row's box after the band arrived, which carries its own fill. */
        val box: DpRect = rowBounds(titleOf(2))
        assertTrue("the playing row is drawn below the band", box.top.value >= cut.bottomPx.toFloat() - 1f)
        /** Every pixel the root painted in this frame. */
        val pixels: PixelMap = rootPixels()
        /** A pixel row inside the playing row, which its fill covers across the pane. */
        val insideRow: Int = (box.top.value + 4f).roundToInt()
        assertEquals("the fill is drawn with its row", scheme.surfaceContainerLow.toArgb(), pixels[0, insideRow].toArgb())
        assertEquals("the band holds nothing but canvas", 0, inkIn(cut, setOf(scheme.surface.toArgb())))
    }

    // What:     `aScrolledPageHopsTheRowNowUnderTheBand` checks the answer follows the scroll.
    // Why:      The band stays where the hinge is and the rows travel under it; after a scroll the band cuts another
    //           row, and that row must come to rest below the band as the first one did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("scrolled", () => { render(flatPage(40)); scrollTo(3); const control = inkIn(band);
    //   handOver(band); expect(control).toBeGreaterThan(0); expect(inkIn(band)).toBe(0); });
    // ```
    /** With the page scrolled by three rows, the band holds no glyph where it held some before the band arrived. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aScrolledPageHopsTheRowNowUnderTheBand() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = PAGE_ROW_COUNT), band = band)
        composeTestRule.onNode(hasScrollAction()).performScrollToIndex(3)
        composeTestRule.waitForIdle()
        /** Band across the text of the row now standing where the hinge lies, read after the scroll. */
        val cut: TabletopBand = dodged(bandOver(titleOf(9)))
        /** Pixels that text paints before the band arrives, which must be more than none. */
        val inkBefore: Int = inkIn(cut, setOf(scheme.surface.toArgb()))
        assertTrue("control: the scrolled text paints $inkBefore pixels", inkBefore > 0)
        handOver(band = band, next = cut)
        assertEquals("no glyph inside the band after the scroll", 0, inkIn(cut, setOf(scheme.surface.toArgb())))
    }

    // What:     `thePlayerScreenHopsTheDecksOwnText` checks the deck's wiring through the real screen.
    // Why:      The deck is one of the four text surfaces E3 names, and it reaches the rule through the screen's own
    //           composition local; a deck that ignored the local would still pass every model case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the deck hops", () => {
    //   render(<PlayerContent tabletopBandPx={band} />); handOver(bandOver(deckTitle));
    //   expect(textIn(band)).toBe(0); expect(control).toBeGreaterThan(0);
    // });
    // ```
    /** A player screen draws no text inside a band that falls across the deck's title. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerScreenHopsTheDecksOwnText() {
        /** Band the case hands the screen after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        composeTestRule.setContent {
            MaterialTheme(colorScheme = scheme) {
                playerContent(
                    model = screenModel(entries = flatPage(count = 4)),
                    pickerOpen = false,
                    actions = screenActions(),
                    tabletopBandPx = band.value,
                )
            }
        }
        composeTestRule.waitForIdle()
        /** The band covering the deck's title as the case measures it, which the screen widens to the floor. */
        val glyphs = composeTestRule.onNode(
            hasTestTag("title-text") and hasAnyAncestor(hasTestTag(TRANSPORT_DECK_TAG)),
            useUnmergedTree = true,
        ).getUnclippedBoundsInRoot()
        val measured = TabletopBand(
            topPx = glyphs.top.value.roundToInt(),
            bottomPx = glyphs.bottom.value.roundToInt(),
        )
        /** The band the screen draws against: the measured one widened to the floor (E2, D110). */
        val cut: TabletopBand = dodged(measured)
        /** Pixels the band holds that carry a text color before it is handed over, which must be more than none. */
        val deckTextColors: Set<Int> = textColors + generatedTextColors
        val textBefore: Int = textIn(pixels = rootPixels(), band = cut, colors = deckTextColors)
        assertTrue("control: the band holds $textBefore text pixels before it arrives", textBefore > 0)
        handOver(band = band, next = measured)
        assertEquals(
            "no glyph inside the band through the deck",
            0,
            textIn(pixels = rootPixels(), band = cut, colors = deckTextColors),
        )
    }

    // What:     `theFolderPickerHopsItsGridAndRailText` checks the other two surfaces E3 names.
    // Why:      The folder grid's cells and the alphabet rail's labels are drawn in one pane, and a band across that
    //           pane must leave both of them clear of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the picker hops", () => {
    //   render(<PlayerContent pickerOpen tabletopBandPx={band} />); handOver(bandOver(name));
    //   expect(textIn(band)).toBe(0); expect(control).toBeGreaterThan(0);
    // });
    // ```
    /** The picker's grid names and rail glyphs are drawn clear of a band that falls across them. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFolderPickerHopsItsGridAndRailText() {
        /** Band the case hands the screen after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        composeTestRule.setContent {
            MaterialTheme(colorScheme = scheme) {
                playerContent(
                    model = screenModel(entries = flatPage(count = 4)),
                    pickerOpen = true,
                    actions = screenActions(),
                    tabletopBandPx = band.value,
                )
            }
        }
        composeTestRule.waitForIdle()
        /** The band covering the grid's second folder name as the case measures it, which the screen widens. */
        val measured: TabletopBand = bandOver(INVENTED_OTHER_FOLDER)
        /** The band the screen draws against: the measured one widened to the floor (E2, D110). */
        val cut: TabletopBand = dodged(measured)
        /** Pixels the band holds that carry a text color before it is handed over, which must be more than none. */
        val pickerTextColors: Set<Int> = textColors + generatedTextColors
        val textBefore: Int = textIn(pixels = rootPixels(), band = cut, colors = pickerTextColors)
        assertTrue("control: the band holds $textBefore text pixels before it arrives", textBefore > 0)
        handOver(band = band, next = measured)
        assertEquals(
            "no glyph inside the band through the picker",
            0,
            textIn(pixels = rootPixels(), band = cut, colors = pickerTextColors),
        )
    }

    /** The screen model of a player showing [entries], with invented folders and a silent deck. */
    private fun screenModel(entries: List<TrackListEntry>): PlayerContentModel = PlayerContentModel(
        sections = listOf(
            RailSection(
                script = RailScript.LATIN,
                label = "A",
                cells = listOf(
                    RailCell(
                        key = "latin-a",
                        label = "A",
                        names = listOf(INVENTED_OTHER_FOLDER),
                    ),
                ),
            ),
        ),
        currentFolder = INVENTED_FOLDER,
        folderTitle = INVENTED_FOLDER,
        entries = entries,
        deck = TransportDeckModel(
            title = INVENTED_DECK_TITLE,
            subtitle = "",
            positionSec = 0.0,
            durationSec = 0.0,
            playing = false,
            mode = PlaybackMode.IN_ORDER,
            shuffleFolderLabel = INVENTED_FOLDER,
        ),
    )

    /** Actions of the screen under test, none of which a case presses. */
    private fun screenActions(): PlayerContentActions = PlayerContentActions(
        onToggleFolderPicker = { },
        onSelectFolder = { },
        onOpen = { },
        onSettings = { },
        onPlay = { },
        deck = TransportDeckActions(
            onSeek = { },
            onPrevious = { },
            onTogglePlay = { },
            onNext = { },
            onSelectMode = { },
        ),
    )
}
