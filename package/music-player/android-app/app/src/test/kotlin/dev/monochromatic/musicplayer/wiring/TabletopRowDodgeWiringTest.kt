// Wiring cases of the track list's dodge of the tabletop hinge band (E3, D130), rendered for real under Robolectric with
// native graphics: the row the band cuts draws its box and no text, the rows above and below keep their text, and no
// row moves, grows or shrinks, so the list stays one continuous scroll.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `trackListPane`, `playerContent` and the module's internal composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Imports from `androidx.compose` bring in the theme, the runtime state, the modifier and the dp units.
// Why:      Each case paints a known background, hands the pane a band and reads the pixels back.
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
import androidx.compose.runtime.Composable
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

// What:     `private const val PANE_QUALIFIER: String = "w400dp-h800dp-mdpi"` sizes the pane the cases render.
// Why:      At one physical pixel per dp a band's pixels are the dp the case read from a node, so no conversion hides a
//           mistake between the two.
//
// In TS you'd write (pseudocode):
// ```ts
// const PANE_QUALIFIER = "w400dp-h800dp-mdpi";
// ```
/** Device qualifiers of the rendered pane: 400 dp wide, 800 dp tall, one physical pixel per dp. */
private const val PANE_QUALIFIER = "w400dp-h800dp-mdpi"

// What:     `private const val DODGE_FLOOR_PX: Int = 110` is the crease floor the pane widens a band by.
// Why:      The pane widens every band it is handed to the project's physical floor (E2, D110), so a case that places a
//           band must know the least band the dodge acts on, or it would read the floor's effect as a defect.
// Gotcha:   110 px is `CREASE_FLOOR_WIDTH_PX`, the 7.5 mm floor on this panel; at one pixel per dp it is also 110 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const DODGE_FLOOR_PX = 110;
// ```
/** Total height in pixels of the band the pane keeps text out of, which is the crease floor of D110. */
private const val DODGE_FLOOR_PX: Int = 110

// What:     `private const val PAGE_ROW_COUNT: Int = 40` is how many rows the scrolled case's page holds.
// Why:      The page must be longer than the pane, so the case can scroll rows across the band instead of fitting them.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_ROW_COUNT = 40;
// ```
/** Rows of the long page the scrolling case draws, which is more than the pane shows at once. */
private const val PAGE_ROW_COUNT: Int = 40

/** Renders the real track list with a tabletop hinge band and reads the pixels it paints back. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PANE_QUALIFIER)
class TabletopRowDodgeWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Scheme with two loud roles, so a pixel says whether it is glyph ink or the canvas behind the list. */
    private val scheme = lightColorScheme(
        primary = Color(0xFFFF0000),
        onPrimary = Color(0xFF0000FF),
        surface = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFF00FF00),
        onSurface = Color(0xFF000000),
    )

    // What:     `private fun show(entries, band, playingIndex)` draws the pane with a state the case can change.
    // Why:      The band's pixels come from a row the pane has already laid out, so a case measures first and hands the
    //           band over afterwards, which needs the band and the playing index to be state the content reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const show = (entries, band, playingIndex) => render(<Pane entries={entries} band={band.value}
    //   playing={playingIndex.value} />);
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

    /** Hands the pane [band] after it has laid its rows out, and waits until the frames that follow are composed. */
    private fun handOver(band: MutableState<TabletopBand?>, next: TabletopBand?) {
        composeTestRule.runOnIdle { band.value = next }
        composeTestRule.waitForIdle()
    }

    /** Bounds in the root of the title text of the row titled [title], read from the unmerged tree. */
    private fun titleBounds(title: String): DpRect =
        composeTestRule.onNode(hasText(title), useUnmergedTree = true).getUnclippedBoundsInRoot()

    /** The clickable row that holds [title], whose bounds are the row's box. */
    private fun rowBox(title: String): SemanticsNodeInteraction =
        composeTestRule.onNode(hasClickAction().and(hasText(title)))

    /** The band covering exactly the title of the row titled [title], in the root's pixels. */
    private fun bandOver(title: String): TabletopBand {
        /** Bounds of that row's title in the root. */
        val bounds: DpRect = titleBounds(title)
        return TabletopBand(topPx = bounds.top.value.roundToInt(), bottomPx = bounds.bottom.value.roundToInt())
    }

    /** The band the pane dodges for [band]: the same band widened to the crease floor around its centre (D110). */
    private fun dodged(band: TabletopBand): TabletopBand {
        /** Middle of the band, which the floor is shared around. */
        val centre: Int = (band.topPx + band.bottomPx) / 2
        /** Half of the taller of the floor and the band's own height. */
        val half: Int = maxOf(DODGE_FLOOR_PX, band.bottomPx - band.topPx) / 2
        return TabletopBand(topPx = centre - half, bottomPx = centre + half)
    }

    /** The root as a pixel map, from which the cases count the pixels a glyph painted. */
    private fun rootPixels(): PixelMap = composeTestRule.onRoot().captureToImage().toPixelMap()

    // What:     `private fun inkIn(band, backgrounds)` counts the pixels of the band that are not one of the backgrounds.
    // Why:      A glyph is the only thing inside the band that is not the canvas or, on the playing row, its fill, so a
    //           count of zero is a band a reader sees no text in while the fill still reaches it (D130).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inkIn = (band, backgrounds) => count(pixels, (x, y) => inBand(y) && !backgrounds.has(pixel(x, y)));
    // ```
    /** Count of pixels inside [band] whose color is none of [backgrounds], counted across the pane's whole width. */
    private fun inkIn(band: TabletopBand, backgrounds: Set<Int>): Int {
        /** Every pixel the root painted in this frame. */
        val pixels: PixelMap = rootPixels()
        /** Running count of the pixels the band holds that are neither a glyph nor a background. */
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

    /** The colors the list paints behind its text: the canvas alone, or the canvas and the playing row's fill. */
    private val canvasOnly: Set<Int> get() = setOf(scheme.surface.toArgb())

    /** The colors behind the text of a page whose playing row is filled with the current-row role (D42). */
    private val canvasAndFill: Set<Int> get() = setOf(scheme.surface.toArgb(), scheme.surfaceContainerLow.toArgb())

    // What:     `theRowTheBandCutsDrawsItsBoxAndNoText` checks E3's own case after the band arrives.
    // Why:      This is the whole rule: with the band over the third row's title, the band holds no glyph, a title away
    //           from the band is still painted, and every row's box is where it was, so nothing reflowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the band cuts one row", () => {
    //   render(flatPage(5)); const before = boxes();
    //   handOver(bandOver(titleOf(2)));
    //   expect(inkIn(band)).toBe(0); expect(boxes()).toEqual(before);
    // });
    // ```
    /** The band holds no glyph, a title away from it stays painted, and no row's box moves. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRowTheBandCutsDrawsItsBoxAndNoText() {
        /** Band the case hands the pane after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 5), band = band)
        /** Every row's box before the band arrives, which the band must not move. */
        val boxesBefore: List<DpRect> = (0 until 5).map { track -> rowBox(titleOf(track)).getUnclippedBoundsInRoot() }
        /** The band covering the third row's title, widened to the floor as the pane widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(2)))
        // What:     The control proves the probe sees ink at the same pixels before the band arrives.
        // Why:      A band that reads zero because the pane painted nothing there shows no difference; reading ink first
        //           is what makes the zero afterwards a fact about the band.
        /** Pixels the band holds before it is handed over, which must be more than none. */
        val inkBefore: Int = inkIn(cut, canvasOnly)
        assertTrue("control: the band holds $inkBefore ink pixels before it arrives", inkBefore > 0)
        handOver(band = band, next = cut)
        assertEquals("no glyph inside the band", 0, inkIn(cut, canvasOnly))
        assertTrue("a title away from the band stays painted", inkIn(bandOver(titleOf(0)), canvasOnly) > 0)
        /** Every row's box after the band arrived, which must equal the boxes taken before it. */
        val boxesAfter: List<DpRect> = (0 until 5).map { track -> rowBox(titleOf(track)).getUnclippedBoundsInRoot() }
        assertEquals("no row's box moved", boxesBefore, boxesAfter)
    }

    // What:     `theBoxesFillAndNotItsTextReachTheBand` keeps D130 beside the new rule.
    // Why:      D130 allows a row's fill, state layers and ring to reach the crease and only moves its text; a rule
    //           that withheld the playing row's fill would break it, and the fill is what marks the playing track.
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
        assertEquals("the fill spans the band's width", scheme.surfaceContainerLow.toArgb(), pixels[200, inside].toArgb())
        assertEquals("no glyph inside the band", 0, inkIn(cut, canvasAndFill))
    }

    // What:     `aScrolledPageBringsAnotherRowUnderTheBand` checks the answer follows the scroll.
    // Why:      The band stays where the hinge is and the rows travel under it; after a scroll the row it cuts is a
    //           different one, and the band must be as empty as it was before, while the same pixels held ink before the
    //           band arrived at that same scroll position.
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
    fun aScrolledPageBringsAnotherRowUnderTheBand() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = PAGE_ROW_COUNT), band = band)
        composeTestRule.onNode(hasScrollAction()).performScrollToIndex(3)
        composeTestRule.waitForIdle()
        /** Band across the title of the row now standing where the hinge lies, read after the scroll. */
        val cut: TabletopBand = dodged(bandOver(titleOf(9)))
        /** Pixels that title paints before the band arrives, which must be more than none. */
        val inkBefore: Int = inkIn(cut, canvasOnly)
        assertTrue("control: the scrolled title paints $inkBefore pixels", inkBefore > 0)
        handOver(band = band, next = cut)
        assertEquals("no glyph inside the band after the scroll", 0, inkIn(cut, canvasOnly))
    }

    // What:     `aShortListThatNeverReachesTheBandKeepsEveryTitle` checks a folder too short to meet the hinge.
    // Why:      A folder of a few tracks on a tall screen ends above the band, and no title may leave for a band that
    //           lies below the whole list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a short list", () => {
    //   render(flatPage(2)); handOver(band(600, 648)); expect(inkIn(titleOf(0))).toBeGreaterThan(0);
    // });
    // ```
    /** With the band far below a two-row folder, both titles keep their pixels. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aShortListThatNeverReachesTheBandKeepsEveryTitle() {
        /** Band the case hands the pane after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(entries = flatPage(count = 2), band = band)
        /** Bounds of the second row's title, which the band must not reach. */
        val lastTitle: DpRect = titleBounds(titleOf(1))
        /** Band starting one floor below the short folder's last title, so the floor still leaves that title out. */
        val below = TabletopBand(
            topPx = lastTitle.bottom.value.roundToInt() + DODGE_FLOOR_PX,
            bottomPx = lastTitle.bottom.value.roundToInt() + 2 * DODGE_FLOOR_PX,
        )
        handOver(band = band, next = below)
        assertTrue("the second title stays painted", inkIn(bandOver(titleOf(1)), canvasOnly) > 0)
        assertTrue("the first title stays painted", inkIn(bandOver(titleOf(0)), canvasOnly) > 0)
    }

    // What:     `thePlayerScreenHandsTheBandToItsTrackList` checks the provider between the fold and the list.
    // Why:      The band reaches the pane through `playerContent`'s provider; a pane that reads the local correctly still
    //           dodge nothing if the screen never provides it, which only a case over the real screen can see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the screen provides the band", () => {
    //   render(<PlayerContent tabletopBandPx={band} />); expect(inkIn(band)).toBe(0);
    // });
    // ```
    /** A player screen at cover width paints no title inside the band its caller gives it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerScreenHandsTheBandToItsTrackList() {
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
        /** The band covering the second row's title, widened to the floor as the pane widens it. */
        val cut: TabletopBand = dodged(bandOver(titleOf(1)))
        /** Pixels the band holds before it is handed over, which must be more than none. */
        val inkBefore: Int = inkIn(cut, canvasOnly)
        assertTrue("control: the band holds $inkBefore ink pixels before it arrives", inkBefore > 0)
        handOver(band = band, next = cut)
        assertEquals("no glyph inside the band through the screen", 0, inkIn(cut, canvasOnly))
    }

    /** The screen model of a player showing [entries], with an invented folder and a silent deck. */
    private fun screenModel(entries: List<TrackListEntry>): PlayerContentModel = PlayerContentModel(
        sections = emptyList(),
        currentFolder = "Album",
        folderTitle = "Album",
        entries = entries,
        deck = TransportDeckModel(
            title = titleOf(0),
            subtitle = "",
            positionSec = 0.0,
            durationSec = 0.0,
            playing = false,
            mode = PlaybackMode.IN_ORDER,
            shuffleFolderLabel = "Album",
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
