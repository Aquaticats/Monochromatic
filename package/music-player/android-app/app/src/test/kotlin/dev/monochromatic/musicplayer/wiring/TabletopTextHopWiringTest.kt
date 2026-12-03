// Wiring cases of E3's hop, rendered for real under Robolectric with native graphics: a text the hinge band would cut
// is painted somewhere else instead of being withheld, a band that falls between two texts paints the window exactly
// as it was, a row's fill still reaches the band while no glyph does, and the player screen's deck and folder picker
// hop their own text through the same modifier.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `trackListPane`, `folderPickerPane`, `playerContent` and the module's composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Imports from `androidx.compose` bring in the theme, the runtime state, the modifier and the dp units.
// Why:      Each case paints a known background, hands the surface a band and reads the pixels back.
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
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.unit.DpRect
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailScript
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.trackListPane
import kotlin.math.roundToInt
import org.junit.Assert.assertArrayEquals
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
// Why:      The picker case needs a folder name it can find by text, and no name here comes from a real library.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_FOLDER = "Album";
// ```
/** Name of the invented folder the picker opens on, which the top row and the grid heading also carry. */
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

/** Renders the real text surfaces with a tabletop hinge band and reads the pixels they paint back. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PANE_QUALIFIER)
class TabletopTextHopWiringTest {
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

    /** Hands the surface [band] after it laid its content out, and waits for the frames that follow to compose. */
    private fun handOver(band: MutableState<TabletopBand?>, next: TabletopBand?) {
        composeTestRule.runOnIdle { band.value = next }
        composeTestRule.waitForIdle()
    }

    /** Bounds in the root of the text [text], read from the unmerged tree. */
    private fun textBounds(text: String): DpRect =
        composeTestRule.onNode(hasText(text), useUnmergedTree = true).getUnclippedBoundsInRoot()

    /** The clickable row that holds [title], whose bounds are the row's box. */
    private fun rowBox(title: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasClickAction().and(hasText(title)))

    /** The band covering exactly the text [text], in the root's pixels. */
    private fun bandOver(text: String): TabletopBand {
        /** Bounds of that text in the root. */
        val bounds: DpRect = textBounds(text = text)
        return TabletopBand(topPx = bounds.top.value.roundToInt(), bottomPx = bounds.bottom.value.roundToInt())
    }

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

    // What:     `private fun argbOf(pixels: PixelMap)` flattens a pixel map into the colors it painted, row by row.
    // Why:      Comparing two frames of the same window is comparing their colors, and an array compares element by
    //           element in JUnit where two pixel maps do not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argbOf = (pixels) => pixels.toIntArray();
    // ```
    /** Every pixel of [pixels] as an ARGB color, in row-major order. */
    private fun argbOf(pixels: PixelMap): IntArray {
        /** Colors of [pixels], filled in as the rows are read. */
        val colors: IntArray = IntArray(pixels.width * pixels.height)
        for (y in 0 until pixels.height) {
            for (x in 0 until pixels.width) {
                colors[y * pixels.width + x] = pixels[x, y].toArgb()
            }
        }
        return colors
    }

    /** Colors the list paints behind its text: the canvas alone, or the canvas and the playing row's fill (D42). */
    private val canvasAndFill: Set<Int> get() = setOf(scheme.surface.toArgb(), scheme.surfaceContainerLow.toArgb())

    // What:     `inkIn(band, backgrounds)` counts the pixels of the band that are not one of the backgrounds.
    // Why:      A glyph is the only thing inside the band that is not the canvas or, on the playing row, its fill, so a
    //           count of zero is a band a reader sees no text in while the fill still reaches it (D130).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inkIn = (band, backgrounds) => count(pixels, (x, y) => inBand(y) && !backgrounds.has(pixel(x, y)));
    // ```
    /** Count of pixels inside [band] whose color is none of [backgrounds], counted across the root's whole width. */
    private fun inkIn(band: TabletopBand, backgrounds: Set<Int>): Int =
        inkIn(pixels = rootPixels(), band = band, backgrounds = backgrounds)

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

    // What:     `pixelsInInk(pixels, backgrounds)` gathers every pixel whose color is not a background.
    // Why:      "The text moved" is exactly that some pixels that were canvas are ink now and some that were ink are
    //           canvas now; a withheld text would only ever lose pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pixelsInInk = (pixels, backgrounds) => new Set(positions where !backgrounds.has(pixel));
    // ```
    /** Positions of the root's ink pixels, keyed by their row and column. */
    private fun pixelsInInk(pixels: PixelMap, backgrounds: Set<Int>): Set<Pair<Int, Int>> {
        /** Every position of [pixels] whose color is not a background. */
        val inked: MutableSet<Pair<Int, Int>> = mutableSetOf()
        for (y in 0 until pixels.height) {
            for (x in 0 until pixels.width) {
                if (!backgrounds.contains(pixels[x, y].toArgb())) {
                    inked.add(y to x)
                }
            }
        }
        return inked
    }

    // What:     `theRowTheBandCutsHopsItsTextInsteadOfHidingIt` checks E3's own case after the band arrives.
    // Why:      This is the whole rule: with the band over the third row's text, the band holds no glyph, pixels that
    //           were ink became canvas and pixels that were canvas became ink, and every row's box is where it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the band cuts one row", () => {
    //   render(flatPage(5)); const before = ink(); handOver(bandOver(titleOf(2)));
    //   expect(inkIn(band)).toBe(0); expect(gainedCanvas).toBeGreaterThan(0); expect(gainedInk).toBeGreaterThan(0);
    // });
    // ```
    /** The band holds no glyph, the text is painted elsewhere, and no row's box moves. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowTheBandCutsHopsItsTextInsteadOfHidingIt() {
        /** Band the case hands the pane after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** Every row's box before the band arrives, which the band must not move. */
        val boxesBefore: List<DpRect> = (0 until 5).map { track -> rowBox(titleOf(track)).getUnclippedBoundsInRoot() }
        /** Pixels the root painted before the band arrived. */
        val before: PixelMap = rootPixels()
        /** The band covering the third row's text, widened to the floor as the pane widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(2)))
        /** Pixels the band holds before it is handed over, which must be more than none. */
        val inkBefore: Int = inkIn(pixels = before, band = cut, backgrounds = setOf(scheme.surface.toArgb()))
        assertTrue("control: the band holds $inkBefore ink pixels before it arrives", inkBefore > 0)
        handOver(band = band, next = cut)
        assertEquals("no glyph inside the band", 0, inkIn(cut, setOf(scheme.surface.toArgb())))
        /** Pixels the root painted after the band arrived. */
        val after: PixelMap = rootPixels()
        /** Positions that were ink and are canvas now: the place the text left. */
        val left: Set<Pair<Int, Int>> = pixelsInInk(before, setOf(scheme.surface.toArgb()))
            .minus(pixelsInInk(after, setOf(scheme.surface.toArgb())))
        /** Positions that were canvas and are ink now: the place the text hopped to. */
        val arrived: Set<Pair<Int, Int>> = pixelsInInk(after, setOf(scheme.surface.toArgb()))
            .minus(pixelsInInk(before, setOf(scheme.surface.toArgb())))
        assertTrue("the text left ${left.size} pixels behind", left.isNotEmpty())
        assertTrue("the text arrived at ${arrived.size} pixels", arrived.isNotEmpty())
        /** Every row's box after the band arrived, which must equal the boxes taken before it. */
        val boxesAfter: List<DpRect> = (0 until 5).map { track -> rowBox(titleOf(track)).getUnclippedBoundsInRoot() }
        assertEquals("no row's box moved", boxesBefore, boxesAfter)
    }

    // What:     `aBandBetweenTwoTextsPaintsTheWindowExactlyAsBefore` checks the rule's other half.
    // Why:      A band that falls in the gap between two texts touches no glyph, so nothing may move: the same pixels
    //           must come back, which no hop and no withheld text can pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a band between texts", () => { render(flatPage(5)); const before = pixels();
    //   handOver(gapBand); expect(pixels()).toEqual(before); });
    // ```
    /** A band that touches no text leaves every pixel of the window where it was. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aBandBetweenTwoTextsPaintsTheWindowExactlyAsBefore() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** Pixels the root painted before the band arrived. */
        val before: PixelMap = rootPixels()
        /** Bottom edge of the first row's text, which is where the gap above the second row's text begins. */
        val gapStart: Int = textBounds(titleOf(0)).bottom.value.roundToInt()
        /** Top edge of the second row's text, which is where that gap ends. */
        val gapEnd: Int = textBounds(titleOf(1)).top.value.roundToInt()
        assertTrue("the case needs a gap between two texts", gapEnd > gapStart)
        handOver(band = band, next = TabletopBand(topPx = gapStart, bottomPx = gapEnd))
        assertArrayEquals(
            "nothing may move for a band that touches no text",
            argbOf(before),
            argbOf(rootPixels()),
        )
    }

    // What:     `theBoxesFillAndNotItsTextReachTheBand` keeps D130 beside the new rule.
    // Why:      D130 allows a row's fill, state layers and ring to reach the crease and only moves its text; a rule
    //           that withheld the playing row's fill would break it, and the fill marks the playing track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the fill reaches the band", () => {
    //   render(flatPage(5), { playing: libraryIndexOf(2) }); handOver(boxBand(titleOf(2)));
    //   expect(pixel(200, bandMiddle)).toBe(fill);
    // });
    // ```
    /** With the band over the playing row's box, the band holds that row's fill and no glyph. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theBoxesFillAndNotItsTextReachTheBand() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band, playingIndex = libraryIndexOf(2))
        /** The playing row's box in the root, which is wider than its title and holds the fill. */
        val box: DpRect = rowBox(titleOf(2)).getUnclippedBoundsInRoot()
        /** Band covering the row's box, widened to the floor as the pane widens it. */
        val cut: TabletopBand = dodged(
            TabletopBand(topPx = box.top.value.roundToInt(), bottomPx = box.bottom.value.roundToInt()),
        )
        handOver(band = band, next = cut)
        /** Every pixel the root painted in this frame. */
        val pixels: PixelMap = rootPixels()
        /** A pixel row inside the band and inside the row, away from its title's first column. */
        val inside: Int = (cut.topPx + cut.bottomPx) / 2
        assertEquals("the fill reaches the band", scheme.surfaceContainerLow.toArgb(), pixels[0, inside].toArgb())
        assertEquals("no glyph inside the band", 0, inkIn(cut, canvasAndFill))
    }

    // What:     `aScrolledPageHopsTheTextNowUnderTheBand` checks the answer follows the scroll.
    // Why:      The band stays where the hinge is and the rows travel under it; after a scroll the band cuts another
    //           row, and that row's text must be drawn clear of the band as the first one was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("scrolled", () => {
    //   render(flatPage(40)); scrollTo(3); const control = inkIn(band);
    //   handOver(band); expect(control).toBeGreaterThan(0); expect(inkIn(band)).toBe(0);
    // });
    // ```
    /** With the page scrolled by three rows, the band holds no glyph where it held some before the band arrived. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aScrolledPageHopsTheTextNowUnderTheBand() {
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
    //   expect(inkIn(band)).toBe(0); expect(control).toBeGreaterThan(0);
    // });
    // ```
    /** A player screen at cover width draws no glyph inside a band that falls across the deck's title. */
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
        val measured: TabletopBand = bandOver(INVENTED_DECK_TITLE)
        /** The band the screen draws against: the measured one widened to the floor (E2, D110). */
        val cut: TabletopBand = dodged(measured)
        /** Pixels the root painted before the band arrives. */
        val before: PixelMap = rootPixels()
        /** Pixels the band holds that carry a text color before it is handed over, which must be more than none. */
        val textBefore: Int = textIn(pixels = before, band = cut, colors = textColors)
        assertTrue("control: the band holds $textBefore text pixels before it arrives", textBefore > 0)
        handOver(band = band, next = measured)
        assertEquals(
            "no glyph inside the band through the deck",
            0,
            textIn(pixels = rootPixels(), band = cut, colors = textColors),
        )
    }

    // What:     `theFolderPickerHopsItsGridAndRailText` checks the other two surfaces E3 names.
    // Why:      The folder grid's names and the alphabet rail's glyphs are drawn in one pane, and a band across that
    //           pane must leave both of them clear of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the picker hops", () => {
    //   render(<PlayerContent pickerOpen tabletopBandPx={band} />); handOver(bandOver(name));
    //   expect(inkIn(band)).toBe(0); expect(control).toBeGreaterThan(0);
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
        /** Pixels the root painted before the band arrives. */
        val before: PixelMap = rootPixels()
        /** Pixels the band holds that carry a text color before it is handed over, which must be more than none. */
        val textBefore: Int = textIn(pixels = before, band = cut, colors = textColors)
        assertTrue("control: the band holds $textBefore text pixels before it arrives", textBefore > 0)
        handOver(band = band, next = measured)
        assertEquals(
            "no glyph inside the band through the picker's grid and rail",
            0,
            textIn(pixels = rootPixels(), band = cut, colors = textColors),
        )
    }

    /** The screen model of a player showing [entries], with invented folders and a silent deck. */
    private fun screenModel(entries: List<TrackListEntry>): PlayerContentModel = PlayerContentModel(
        sections = listOf(
            RailSection(
                script = RailScript.LATIN,
                label = RailScript.LATIN.label,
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
