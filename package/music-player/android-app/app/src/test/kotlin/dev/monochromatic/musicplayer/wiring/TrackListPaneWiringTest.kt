// Wiring cases of the track list pane, rendered for real under Robolectric with the Compose test rule: which row
// carries the playing marker, where the list opens, and what moves it. Pure functions behind these sites have their own
// JVM tests; these cases cover the Compose call sites that pass them their arguments.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `trackListPane` and the internal composition locals of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.height
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.HostKeyLocalReveal
import dev.monochromatic.musicplayer.HostKeyLocalRevealFolder
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.LocalTrackRowLines
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.appDrawnInsideGenerated
import dev.monochromatic.musicplayer.core.TemplateBridge
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.TrackRowLineSource
import dev.monochromatic.musicplayer.generatedScreenHost
import dev.monochromatic.musicplayer.trackListPane
import java.util.concurrent.ConcurrentHashMap
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Template whose supporting line is the file extension, so every invented row shows `mp3`. */
private const val EXTENSION_LINE_TEMPLATE: String = "\$mi(ext)\$"

/** The supporting line that [EXTENSION_LINE_TEMPLATE] gives the invented `.mp3` rows. */
private const val EXTENSION_LINE: String = "mp3"

/** Rows of the long page the first-frame scroll and scroll-step cases draw. */
private const val ROW_LINE_PAGE_ROWS: Int = 64

/** Row of the long page a case opens the list on. */
private const val OPENING_MIDDLE_ROW: Int = 5_000

/** Extra rows after [OPENING_MIDDLE_ROW] so the opened page extends below the screen. */
private const val MIDDLE_PAGE_ROWS: Int = OPENING_MIDDLE_ROW + ROW_LINE_PAGE_ROWS

/** Rows the fling case scrolls through. */
private const val FLING_ROWS: Int = 1_000

/** Rows one fling step moves, which is smaller than one block of neighboring rows. */
private const val FLING_STEP_ROWS: Int = 10

/** Rows a block of neighboring rows holds, the unit the shared crate's calls are counted in. */
private const val EXPECTED_BLOCK_ROWS: Int = 32

/** Most frames a case waits for the list to show the row it opened on. */
private const val OPENING_FRAME_LIMIT: Int = 20

/** Most pixels two lines of text gain when each is rounded up to whole pixels. */
private const val TWO_LINES_ROUNDED_PX: Float = 2f

/** Slack in pixels when comparing a first-frame row height with its settled height. */
private const val HEIGHT_SLACK_PX: Float = 1f

/** Prefix of every invented track title, which tells a row's title text from its supporting line. */
private const val TRACK_TITLE_PREFIX: String = "Track "

// What:     `class TrackListPaneWiringTest` groups the cases of the real track list pane.
// Why:      The pane reads the playing index, the reveal counts and the row-line source from composition locals and
//           hands them to the scroll rules and to every row; a wrong argument at any of those calls passes every
//           pure-function test, so each case here pins one of them through what the screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("TrackListPane wiring", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [trackListPane] with invented rows and asserts the playing marker and the scroll position it produces. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h800dp-mdpi")
class TrackListPaneWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The three counters the host passes to the pane through composition locals, changed by the cases. */
    private class HostInputs {
        /** Library index of the playing track, or null when none is loaded. */
        val playing: MutableState<Int?> = mutableStateOf(null)

        /** Count of reveal requests, which the host raises when the deck's track part is tapped. */
        val reveal: MutableState<Int> = mutableStateOf(0)

        /** Count of folder reveal requests, which the host raises when the deck's folder part is tapped. */
        val folderReveal: MutableState<Int> = mutableStateOf(0)
    }

    // What:     `@Composable private fun paneUnderTest(...)` draws the pane the way the host does.
    // Why:      The host provides the playing index, the reveal counts and the line source as composition locals around
    //           the player content, and gives the pane its entries; the cases do the same with invented values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const PaneUnderTest = ({ entries, inputs, lines }) => (
    //   <Providers playing={inputs.playing} reveal={inputs.reveal} ...><TrackListPane entries={entries} /></Providers>
    // );
    // ```
    /** Draws [entries] in the real pane with the locals the host would provide, read from [inputs] on each frame. */
    @Composable
    private fun paneUnderTest(entries: List<TrackListEntry>, inputs: HostInputs, lines: TrackRowLineSource? = null) {
        MaterialTheme {
            CompositionLocalProvider(
                LocalPlayingIndex provides inputs.playing.value,
                HostKeyLocalReveal provides inputs.reveal.value,
                HostKeyLocalRevealFolder provides inputs.folderReveal.value,
                LocalTrackRowLines provides lines,
            ) {
                trackListPane(
                    entries = entries,
                    onPlay = { },
                    onOpenMenu = null,
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
    }

    /** Shows [entries] in the pane and waits until the first frame is composed. */
    private fun show(entries: List<TrackListEntry>, inputs: HostInputs, lines: TrackRowLineSource? = null) {
        composeTestRule.setContent { paneUnderTest(entries = entries, inputs = inputs, lines = lines) }
        composeTestRule.waitForIdle()
    }

    /** Changes the host's inputs on the UI thread and waits until the resulting frames are composed. */
    private fun change(change: () -> Unit) {
        composeTestRule.runOnIdle(change)
        composeTestRule.waitForIdle()
    }

    /** Waits, for at most [WAIT_LIMIT_MS], until the row titled [title] is on screen. */
    private fun awaitRow(title: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(title) > 0
        }
    }

    /** Count of rows whose one spoken name is [title], zero when the list has not composed that row. */
    private fun countNodesWithText(title: String): Int =
        composeTestRule.rowsTitled(title)

    // What:     `@Test fun onlyThePlayingRowSaysItIsTheCurrentTrack()` checks which row tells TalkBack it is the current track.
    // Why:      The rows arrive unflagged, so the marker exists only if the pane passes the playing index to
    //           `rowWithPlayingFlag`; dropping the call, or its argument, leaves every row unmarked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one marked row", () => { render({ playing: 1003 }); expect(current("Track 03")).toBe(true); });
    // ```
    /** With the track at position 3 playing, that row says it is the current track and its neighbours say no state. */
    @Test(timeout = CASE_LIMIT_MS)
    fun onlyThePlayingRowSaysItIsTheCurrentTrack() {
        /** Inputs of a host that is playing the track numbered 3. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(3)
        show(flatPage(count = 8), inputs)
        composeTestRule.onNode(rowNamed(titleOf(3))).assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(2))).assert(hasNoStateDescription())
        composeTestRule.onNode(rowNamed(titleOf(4))).assert(hasNoStateDescription())
        composeTestRule.onNode(rowNamed(titleOf(0))).assert(hasNoStateDescription())
    }

    // What:     `@Test fun theMarkerFollowsTheLibraryIndexNotThePosition()` checks the pane names the playing row by
    //           library index.
    // Why:      An index that equals no position (or the position of another row) must still mark the row that holds
    //           the index; a row is marked by `indexInLibrary`, never by its place in the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("marker by index", () => { render({ playing: 1005 }); expect(current("Track 05")).toBe(true); });
    // ```
    /** The playing index 1005 says track 5 is the current track, and the row at position 5 of a shifted page is not mistaken. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMarkerFollowsTheLibraryIndexNotThePosition() {
        /** Inputs of a host that is playing the track numbered 5. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(5)
        /** A page whose first position holds a header, so every row sits one position after its number. */
        val shifted: List<TrackListEntry> =
            listOf(TrackListEntry.HeaderEntry(name = "Alpha", trackCount = 8)) + flatPage(count = 8)
        show(shifted, inputs)
        composeTestRule.onNode(rowNamed(titleOf(5))).assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(6))).assert(hasNoStateDescription())
        composeTestRule.onNode(rowNamed(titleOf(4))).assert(hasNoStateDescription())
    }

    // What:     `@Test fun theMarkerMovesWhenThePlayingTrackChanges()` checks a track change moves the marker.
    // Why:      The pane reads the playing index from the local on every frame, so a new value must unmark the old
    //           row and mark the new one without a new set of entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("marker moves", () => { render({ playing: 1003 }); setPlaying(1005); expect(current("Track 05")).toBe(true); });
    // ```
    /** Changing the playing index from track 3 to track 5 moves the current-track state between those two rows. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMarkerMovesWhenThePlayingTrackChanges() {
        /** Inputs of a host that starts on the track numbered 3. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(3)
        show(flatPage(count = 8), inputs)
        change { inputs.playing.value = libraryIndexOf(5) }
        composeTestRule.onNode(rowNamed(titleOf(5))).assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(3))).assert(hasNoStateDescription())
    }

    // What:     `@Test fun noPlayingTrackLeavesEveryRowUnmarked()` checks the marker clears when playback is gone.
    // Why:      A row may arrive flagged current from an older build of the entries; the playing index alone decides,
    //           so a null index must clear it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no marker", () => { render({ playing: null, rows: [flagged(2)] }); expect(current("Track 02")).toBe(false); });
    // ```
    /** A row flagged current by its entry says no state while no track is playing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun noPlayingTrackLeavesEveryRowUnmarked() {
        /** Inputs of a host with no track loaded. */
        val inputs = HostInputs()
        /** Rows in which the one at position 2 arrives flagged current. */
        val entries: List<TrackListEntry> =
            flatPage(count = 8).mapIndexed { at, entry -> if (at == 2) trackEntry(2, flaggedCurrent = true) else entry }
        show(entries, inputs)
        composeTestRule.onNode(rowNamed(titleOf(2))).assert(hasNoStateDescription())
        composeTestRule.onNode(rowNamed(titleOf(0))).assert(hasNoStateDescription())
    }

    // What:     `@Test fun thePageOpensOnThePlayingRow()` checks where a page starts when it holds the playing row.
    // Why:      The page effect scrolls to `pageEntryScrollTarget(entries, playingIndex)`; a wrong index or entry list
    //           there leaves the page at its top, which no pure-function test of the target can see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("opens on the playing row", () => { render({ playing: 1040, rows: 60 }); expect(visible("Track 40")).toBe(true); });
    // ```
    /** A page of sixty rows entered with track 40 playing shows that row and not the first one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePageOpensOnThePlayingRow() {
        /** Inputs of a host playing the track numbered 40. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(40)
        show(flatPage(count = 60), inputs)
        awaitRow(titleOf(40))
        composeTestRule.onNode(rowNamed(titleOf(40))).assertIsDisplayed().assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(0))).assertDoesNotExist()
    }

    // What:     `@Test fun thePageOpensOnThePlayingRowBehindHeaders()` checks the target is a position, not an index.
    // Why:      Headers shift every later row, so the row of track 50 sits at position 52 of the folded page; a target
    //           built from the library index or from a header-blind count would land elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("opens on a row behind headers", () => { render({ playing: 1050, rows: folded }); expect(visible("Track 50")).toBe(true); });
    // ```
    /** On the folded page, entering with track 50 playing shows its row and hides the rows near the top. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePageOpensOnThePlayingRowBehindHeaders() {
        /** Inputs of a host playing the track numbered 50, under the second subfolder. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(50)
        show(foldedPage(), inputs)
        awaitRow(titleOf(50))
        composeTestRule.onNode(rowNamed(titleOf(50))).assertIsDisplayed().assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(0))).assertDoesNotExist()
    }

    // What:     `@Test fun aPageWithoutThePlayingRowOpensAtTheTop()` checks the fallback target.
    // Why:      A page that does not hold the playing track starts at its top; the target must not be the playing index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("opens at the top", () => { render({ playing: 5000, rows: 60 }); expect(visible("Track 00")).toBe(true); });
    // ```
    /** With a playing index that no row holds, the page shows its first row and not a late one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPageWithoutThePlayingRowOpensAtTheTop() {
        /** Inputs of a host playing a track from another folder. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(500)
        show(flatPage(count = 60), inputs)
        composeTestRule.onNode(rowNamed(titleOf(0))).assertIsDisplayed()
        composeTestRule.onNode(rowNamed(titleOf(40))).assertDoesNotExist()
    }

    // What:     `@Test fun aTrackChangeNeverMovesTheList()` checks that playing a new track leaves the list in place.
    // Why:      The list moves only on entry, on a page change and on a reveal request; the playing index feeds the
    //           reveal but must never scroll by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no scroll on track change", () => { render({ playing: null }); setPlaying(1040); expect(visible("Track 40")).toBe(false); });
    // ```
    /** Starting playback of track 40 on a page shown from its top does not scroll to that row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTrackChangeNeverMovesTheList() {
        /** Inputs of a host with no track loaded at first. */
        val inputs = HostInputs()
        show(flatPage(count = 60), inputs)
        change { inputs.playing.value = libraryIndexOf(40) }
        composeTestRule.onNode(rowNamed(titleOf(0))).assertIsDisplayed()
        composeTestRule.onNode(rowNamed(titleOf(40))).assertDoesNotExist()
    }

    // What:     `@Test fun aRevealRequestScrollsToThePlayingRow()` checks the reveal reaches the playing row.
    // Why:      The reveal effect scrolls to the position that `currentPositionOf(entries, playingIndex)` gives; with
    //           the wrong index that position is null and the request does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("reveal", () => { render({ playing: null }); setPlaying(1040); reveal(); expect(visible("Track 40")).toBe(true); });
    // ```
    /** After a track far below the screen starts, one reveal request brings its row into view. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRevealRequestScrollsToThePlayingRow() {
        /** Inputs of a host that starts without a track, then plays track 40. */
        val inputs = HostInputs()
        show(flatPage(count = 60), inputs)
        change { inputs.playing.value = libraryIndexOf(40) }
        change { inputs.reveal.value += 1 }
        awaitRow(titleOf(40))
        composeTestRule.onNode(rowNamed(titleOf(40))).assertIsDisplayed().assert(currentTrackRowState())
        composeTestRule.onNode(rowNamed(titleOf(0))).assertDoesNotExist()
    }

    // What:     `@Test fun aRevealRequestWithoutAPlayingRowDoesNotMoveTheList()` checks the reveal guard.
    // Why:      With no row to reveal the request must leave the list where it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("reveal without a row", () => { render({ playing: null }); reveal(); expect(visible("Track 00")).toBe(true); });
    // ```
    /** A reveal request while nothing plays keeps the first row on screen. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRevealRequestWithoutAPlayingRowDoesNotMoveTheList() {
        /** Inputs of a host with no track loaded. */
        val inputs = HostInputs()
        show(flatPage(count = 60), inputs)
        change { inputs.reveal.value += 1 }
        composeTestRule.onNode(rowNamed(titleOf(0))).assertIsDisplayed()
    }

    // What:     `@Test fun aFolderRevealScrollsToTheHeaderOfThePlayingFolder()` checks the folder reveal target.
    // Why:      The folder reveal scrolls to `folderScrollIndexFor(entries, playingIndex)`; with the wrong index the
    //           target is the first item and the request leaves the list at its top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("folder reveal", () => { render({ playing: null }); setPlaying(1050); revealFolder(); expect(visible("Beta")).toBe(true); });
    // ```
    /** With a track under "Beta" playing, one folder reveal request puts the "Beta" header on screen. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFolderRevealScrollsToTheHeaderOfThePlayingFolder() {
        /** Inputs of a host that starts without a track, then plays track 50, under "Beta". */
        val inputs = HostInputs()
        show(foldedPage(), inputs)
        change { inputs.playing.value = libraryIndexOf(50) }
        change { inputs.folderReveal.value += 1 }
        awaitRow("Beta")
        composeTestRule.onNode(hasTestTag("header-text") and hasText("Beta"), useUnmergedTree = true).assertIsDisplayed()
        composeTestRule.onNode(rowNamed(titleOf(0))).assertDoesNotExist()
    }

    // What:     `@Test fun aTrackChangeDoesNotReadTheLinesOfOtherRows()` checks a track change rebuilds no other row.
    // Why:      Each row reads its supporting line through a state of its own, keyed by the row's library index. A
    //           playing change that rebuilt the rows would build those states again and read every row's line again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("lines are not read again", () => { render(); const before = reads(); setPlaying(1005); expect(reads()).toEqual(before); });
    // ```
    /** Moving the playing track between two rows reads no line a second time, for any row in view. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTrackChangeDoesNotReadTheLinesOfOtherRows() {
        /** Count of line reads per library index, kept by the measure lookup the source calls. */
        val reads = ConcurrentHashMap<Int, Int>()
        /** Source whose every call for a row's measure is recorded. */
        val lines = TrackRowLineSource.forPage(
            pageItems = pageItemsOf(count = 8, folder = "Album"),
            template = "\$mi(ext)\$",
            measureOf = { index ->
                reads.merge(index, 1, Int::plus)
                TrackMeasure(durationSec = 1.0)
            },
        )
        /** Inputs of a host that starts on the track numbered 3. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(3)
        show(flatPage(count = 8), inputs, lines)
        /** Reads made while the first frames composed the eight rows. */
        val before: Map<Int, Int> = reads.toMap()
        assertEquals((0 until 8).map { track -> libraryIndexOf(track) }.toSet(), before.keys)
        change { inputs.playing.value = libraryIndexOf(5) }
        assertEquals(before, reads.toMap())
        composeTestRule.onNode(rowNamed(titleOf(5))).assert(currentTrackRowState())
    }

    // What:     `@Test fun everyRowShowsItsOwnSupportingLine()` checks the line source reaches the rows.
    // Why:      The host provides the source through a local and the pane hands it to each row; a source that never
    //           arrives leaves the rows with the entries' own (empty) lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("lines shown", () => { render({ lines: { 1003: "mp3" } }); expect(text("mp3")).toBeDefined(); });
    // ```
    /** With a source that gives only track 3 a line, exactly one row shows that line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyRowShowsItsOwnSupportingLine() {
        /** Source whose line shows only for the track numbered 3, by giving the other rows no path. */
        val lines = TrackRowLineSource.forPage(
            pageItems = pageItemsOf(count = 8, folder = "Album").filter { entry -> entry.index == libraryIndexOf(3) },
            template = "\$mi(ext)\$",
            measureOf = { TrackMeasure(durationSec = 1.0) },
        )
        show(flatPage(count = 8), HostInputs(), lines)
        composeTestRule.onAllNodes(rowNamed(titleOf(3)) and hasContentDescription("mp3", substring = true))
            .assertCountEquals(1)
        assertEquals(1, composeTestRule.rowsNamed("mp3"))
    }

    /** Unclipped bounds in root dp of the clickable row whose merged text includes [title]. */
    private fun rowBounds(title: String): DpRect =
        composeTestRule.onNode(hasClickAction() and rowNamed(title)).getUnclippedBoundsInRoot()

    /** Height in pixels of the row whose title is [title], before any parent clips it to the viewport. */
    private fun rowHeightPx(title: String): Float =
        with(composeTestRule.density) { rowBounds(title).height.toPx() }

    /** Spoken names of one row node, which carry the row's title and supporting line as one name. */
    private fun textsOf(node: SemanticsNode): List<String> =
        node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()

    /** Title at the start of one row node's one spoken name, before its comma and second line. */
    private fun titleOfNode(node: SemanticsNode): String =
        textsOf(node).first { part -> part.startsWith(TRACK_TITLE_PREFIX) }.substringBefore(", ")

    /** Visible row nodes whose box overlaps the list viewport. */
    private fun shownRowNodes(): List<SemanticsNode> {
        /** Bounds of the list viewport, whose edges decide what is on screen. */
        val viewport: Rect = composeTestRule.onNodeWithTag(TRACK_LIST_TAG).fetchSemanticsNode().boundsInRoot
        return composeTestRule.onAllNodes(hasClickAction() and hasContentDescription(TRACK_TITLE_PREFIX, substring = true) and inTrackList()).fetchSemanticsNodes()
            .filter { node -> node.boundsInRoot.bottom > viewport.top && node.boundsInRoot.top < viewport.bottom }
    }

    /** Visible row titles, filtered to rows whose box overlaps the list viewport. */
    private fun shownRowTitles(): Set<String> = shownRowNodes().map { node -> titleOfNode(node) }.toSet()

    /** A row source over the invented `.mp3` page whose lines all come from the shared crate. */
    private fun extensionLines(count: Int): TrackRowLineSource = TrackRowLineSource.forPage(
        pageItems = pageItemsOf(count = count, folder = "Album"),
        template = EXTENSION_LINE_TEMPLATE,
        measureOf = { null },
    )

    /** Renders [entries] with the clock stopped, so the caller can inspect the first frame it asks for. */
    private fun showWithoutAdvancing(entries: List<TrackListEntry>, inputs: HostInputs, lines: TrackRowLineSource) {
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent { paneUnderTest(entries = entries, inputs = inputs, lines = lines) }
    }

    /** The first node carrying [title] that the list has drawn, or null when the row is not composed yet. */
    private fun rowNode(title: String): SemanticsNode? =
        composeTestRule.onAllNodes(hasClickAction() and rowNamed(title)).fetchSemanticsNodes().firstOrNull()

    // What:     `@Test fun aRowScrollingIntoViewHasItsLineAndFinalHeightInItsFirstFrame()` checks a newly visible row.
    // Why:      The list learned its visible rows one frame late, so a row entering the screen drew one line high and
    //           grew in its second frame, moving every row below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("row entering has its line and height then", () => { /* scroll one row, inspect that frame */ });
    // ```
    /** One row scrolled into view shows its line and settled height in the frame it first appears. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRowScrollingIntoViewHasItsLineAndFinalHeightInItsFirstFrame() {
        /** Inputs of a host with no track playing. */
        val inputs = HostInputs()
        /** Source that gives every row the extension line. */
        val lines = extensionLines(ROW_LINE_PAGE_ROWS)
        show(flatPage(count = ROW_LINE_PAGE_ROWS), inputs, lines)
        /** Titles on screen before the scroll. */
        val shownBefore: Set<String> = shownRowTitles()
        /** Title of the first row below the screen before the scroll. */
        val entering: String = (0 until ROW_LINE_PAGE_ROWS).map { track -> titleOf(track) }
            .first { title -> title !in shownBefore }
        /** One row pitch in pixels, which the scroll moves the list by. */
        val pitch: Float = rowHeightPx(titleOf(0))
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performSemanticsAction(SemanticsActions.ScrollBy) { scroll ->
            check(scroll(0f, pitch))
        }
        /** Row that entered, as drawn in the frame it first appears. */
        var first: SemanticsNode? = rowNode(entering)
        var frames = 0
        while (first == null && frames < OPENING_FRAME_LIMIT) {
            composeTestRule.mainClock.advanceTimeByFrame()
            frames += 1
            first = rowNode(entering)
        }
        assertNotNull("the row $entering appeared within $OPENING_FRAME_LIMIT scroll frames", first)
        /** The entering row as drawn in the frame it first appears. */
        val enteringNode: SemanticsNode = first ?: error("the entering row was not composed")
        /** Height of the entering row in that first frame. */
        val firstHeight: Float = rowHeightPx(entering)
        /** Whether that first frame already carries its supporting line. */
        val lineInFirstFrame: Boolean = textsOf(enteringNode).any { name -> name.contains(EXTENSION_LINE) }
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        /** Height of the same row once every line has arrived. */
        val settledHeight: Float = rowHeightPx(entering)
        assertTrue("the entering row shows its line in its first frame", lineInFirstFrame)
        assertEquals("the entering row's first-frame height", settledHeight, firstHeight, HEIGHT_SLACK_PX)
    }

    // What:     `@Test fun aListOpeningInItsMiddleDrawsItsRowsCompleteInTheirFirstFrame()` checks the opening frame.
    // Why:      The warm-up batch held only the first rows of the page, so every row around a far playing track had no
    //           line in the frame the list first showed them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("opening at row 5000", () => { render(playing = 6000); /* inspect first row frame */ });
    // ```
    /** Every row the list shows around row 5000 has its line and settled height in its first frame. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aListOpeningInItsMiddleDrawsItsRowsCompleteInTheirFirstFrame() {
        /** Inputs of a host playing the far track. */
        val inputs = HostInputs()
        inputs.playing.value = libraryIndexOf(OPENING_MIDDLE_ROW)
        /** Source that gives every row the extension line. */
        val lines = extensionLines(MIDDLE_PAGE_ROWS)
        showWithoutAdvancing(flatPage(count = MIDDLE_PAGE_ROWS), inputs, lines)
        /** Title of the far row the page opens on. */
        val target: String = titleOf(OPENING_MIDDLE_ROW)
        /** The row node in the first frame it is composed, or null while it is not shown yet. */
        var targetNode: SemanticsNode? = rowNode(target)
        var frames = 0
        while (targetNode == null && frames < OPENING_FRAME_LIMIT) {
            composeTestRule.mainClock.advanceTimeByFrame()
            frames += 1
            targetNode = rowNode(target)
        }
        assertNotNull("the list opened on row $OPENING_MIDDLE_ROW within $OPENING_FRAME_LIMIT frames", targetNode)
        /** Rows the list shows in that first frame. */
        val firstRows: List<SemanticsNode> = shownRowNodes()
        /** Height in the first frame of each shown row, by title. */
        val firstHeights: Map<String, Float> =
            firstRows.associate { node -> titleOfNode(node) to rowHeightPx(titleOfNode(node)) }
        /** Whether every shown row already carries its supporting line in that first frame. */
        val missingLine: List<String> = firstRows
            .map { node -> titleOfNode(node) }
            .filter { title ->
                val node: SemanticsNode = rowNode(title) ?: error("the row $title disappeared")
                !textsOf(node).any { name -> name.contains(EXTENSION_LINE) }
            }
        assertEquals("rows missing their line in the first frame of the middle page", emptyList<String>(), missingLine)
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        /** Settled height of each shown row, read after every frame ran. */
        val settledHeights: Map<String, Float> = firstHeights.keys.associateWith { title -> rowHeightPx(title) }
        for ((title, firstHeight) in firstHeights) {
            assertEquals(
                "first-frame height of $title",
                settledHeights.getValue(title),
                firstHeight,
                HEIGHT_SLACK_PX,
            )
        }
    }

    // What:     `@Test fun aScrollStepReadsNoRowLineAgainInsideItsBlock()` checks the cost of a one-row scroll.
    // Why:      A new map per scroll step made every row in view read its line again and compose again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("scroll step reads no line again", () => { const before = reads(); scroll(row); expect(reads()).toEqual(before); });
    // ```
    /** Scrolling one row inside a block reads no row's line again, so no row on screen composes again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aScrollStepReadsNoRowLineAgainInsideItsBlock() {
        /** Count of measure reads per library index. */
        val reads = ConcurrentHashMap<Int, Int>()
        /** Source whose every row read is counted. */
        val lines = TrackRowLineSource.forPage(
            pageItems = pageItemsOf(count = ROW_LINE_PAGE_ROWS, folder = "Album"),
            template = EXTENSION_LINE_TEMPLATE,
            measureOf = { index ->
                reads.merge(index, 1, Int::plus)
                TrackMeasure(durationSec = 1.0)
            },
        )
        show(flatPage(count = ROW_LINE_PAGE_ROWS), HostInputs(), lines)
        /** Reads made while the list first drew its rows. */
        val before: Map<Int, Int> = reads.toMap()
        /** One row pitch in pixels. */
        val pitch: Float = rowHeightPx(titleOf(0))
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performSemanticsAction(SemanticsActions.ScrollBy) { scroll ->
            check(scroll(0f, pitch))
        }
        composeTestRule.waitForIdle()
        assertEquals("rows whose line is read again for one row of scroll", before, reads.toMap())
    }

    // What:     `@Test fun aFlingThroughAThousandRowsCallsTheCrateOncePerBlock()` counts the JNI crossings.
    // Why:      Lines still come from the shared crate in few calls; a batch per row or per scroll step would cross
    //           the border far more often than one call for each block of neighboring rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("fling calls per block", () => { const calls = count(); scrollThrough(1000); expect(calls).toBeLessThanOrEqual(...); });
    // ```
    /** Scrolling through a thousand rows crosses the crate once per block of neighboring rows, not per step. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFlingThroughAThousandRowsCallsTheCrateOncePerBlock() {
        /** Source whose lines all cross the shared crate's border. */
        val lines = extensionLines(FLING_ROWS)
        TemplateBridge.callCount = 0
        show(flatPage(count = FLING_ROWS), HostInputs(), lines)
        /** One row pitch in pixels. */
        val pitch: Float = rowHeightPx(titleOf(0))
        /** Pixels one fling step moves the list. */
        val stepPx: Float = pitch * FLING_STEP_ROWS
        var steps = 0
        /** Most steps that could still be needed to reach the last row. */
        val mostSteps: Int = FLING_ROWS / FLING_STEP_ROWS + FLING_STEP_ROWS
        while (countNodesWithText(titleOf(FLING_ROWS - 1)) == 0 && steps < mostSteps) {
            composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performSemanticsAction(SemanticsActions.ScrollBy) { scroll ->
                check(scroll(0f, stepPx))
            }
            composeTestRule.waitForIdle()
            steps += 1
        }
        assertTrue(
            "the fling reached the last row",
            countNodesWithText(titleOf(FLING_ROWS - 1)) > 0,
        )
        /** Calls the shared crate received while the list opened and scrolled through those rows. */
        val calls: Long = TemplateBridge.callCount
        println("row line calls across $FLING_ROWS rows: $calls")
        /** Blocks of neighboring rows the fling could touch. */
        val blocks: Int = (FLING_ROWS + EXPECTED_BLOCK_ROWS - 1) / EXPECTED_BLOCK_ROWS
        assertTrue("crate calls across $FLING_ROWS rows: $calls, at most one per block ($blocks)", calls <= blocks.toLong())
    }

    /**
     * The density a device has at a system text size of [fontScale]. Made from a context it follows Android's text curve,
     * on which large text grows less than small text; a density made from two numbers would scale every size alike.
     */
    private fun deviceDensity(fontScale: Float): Density {
        /** Context of the app under test. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** The device's configuration with the system text size changed. */
        val configuration = Configuration(context.resources.configuration)
        configuration.fontScale = fontScale
        return Density(context.createConfigurationContext(configuration))
    }

    /** Height in dp of one line of [style] at [fontScale]: its size on Android's text curve, times the role's own ratio. */
    private fun lineAt(style: TextStyle, fontScale: Float): Float =
        with(deviceDensity(fontScale)) { style.fontSize.toDp().value } *
            (style.lineHeight.value / style.fontSize.value)

    // What:     `private fun assertARowGrowsOnce(insideTheWindow)` compares a row's height at three system text sizes.
    // Why:      The list measures its rows with one shared measurer. In the whole window, whose sizes hold the system
    //           text size already, a measurer made outside the list's own host counted that size twice, and a row at
    //           double text was a third taller than its lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertARowGrowsOnce(insideTheWindow: boolean): void {
    //   for (const scale of [1.3, 2]) expect(rowHeight(scale)).toBe(room + titleLine(scale) + supportingLine(scale));
    // }
    // ```
    /**
     * At each system text size a row is as tall as its two lines at that size, plus the room it has at 100 percent, in a
     * list that stands alone or, with [insideTheWindow], as the app's own part of a generated window.
     */
    private fun assertARowGrowsOnce(insideTheWindow: Boolean) {
        /** System text size the pane is drawn at, changed by the case. */
        val fontScale: MutableState<Float> = mutableStateOf(1f)
        /** Inputs of a host that plays nothing. */
        val inputs = HostInputs()
        /** Source that gives every row its second line. */
        val lines = extensionLines(8)
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides deviceDensity(fontScale.value)) {
                if (insideTheWindow) {
                    generatedScreenHost {
                        appDrawnInsideGenerated {
                            paneUnderTest(entries = flatPage(count = 8), inputs = inputs, lines = lines)
                        }
                    }
                } else {
                    paneUnderTest(entries = flatPage(count = 8), inputs = inputs, lines = lines)
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Role of a title, and role of the line under it. */
        val title: TextStyle = Typography().bodyLarge
        val supporting: TextStyle = Typography().bodySmall
        /** Room above, between and below the lines, which no text size changes. */
        val room: Float = rowHeightPx(titleOf(1)) - lineAt(title, 1f) - lineAt(supporting, 1f)
        for (scale in listOf(1.3f, 2f)) {
            change { fontScale.value = scale }
            assertEquals(
                "height of a row at a system text size of $scale",
                room + lineAt(title, scale) + lineAt(supporting, scale),
                rowHeightPx(titleOf(1)),
                TWO_LINES_ROUNDED_PX,
            )
        }
    }

    /** A list that stands alone grows its rows with the system text size once. Real fonts give the lines their height. */
    @Test(timeout = CASE_LIMIT_MS)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun aRowGrowsWithTheSystemTextSizeOnce() {
        assertARowGrowsOnce(insideTheWindow = false)
    }

    /** The list in the whole window grows its rows with the system text size once. */
    @Test(timeout = CASE_LIMIT_MS)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun aRowInTheWholeWindowGrowsWithTheSystemTextSizeOnce() {
        assertARowGrowsOnce(insideTheWindow = true)
    }
}
