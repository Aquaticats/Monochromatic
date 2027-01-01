// Wiring cases for D207: names in the Android player's lists take two lines at most and then an ellipsis, a cut name
// still reaches TalkBack whole, rows of different heights still open and reveal correctly, and the playing row keeps
// its height and line break when its song starts.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases render the real track list, folder picker, Search page and template editor.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import dev.monochromatic.musicplayer.HostKeyLocalReveal
import dev.monochromatic.musicplayer.HostKeyLocalRevealFolder
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.NAME_TARGET_MIN
import dev.monochromatic.musicplayer.TemplateEditorActions
import dev.monochromatic.musicplayer.core.PlayingTrackFields
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TrackFields
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.searchPage
import dev.monochromatic.musicplayer.templateEditor
import dev.monochromatic.musicplayer.trackListPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** An invented title that needs more than two lines in a list row. */
private const val LONG_TITLE: String =
    "An invented song title that keeps going across the pane and needs more than two lines to show every word of it"

/** An invented supporting line that needs more than two lines in a list row. */
private const val LONG_LINE: String =
    "An invented supporting line that keeps going across the pane and needs more than two lines to show every word of it, " +
        "and it goes on with another long invented phrase so that a small supporting type needs a third line to show the rest"

/** An invented subfolder heading that needs more than two lines in the track list. */
private const val LONG_HEADING: String =
    "An invented subfolder heading that keeps going across the pane and needs more than two lines to show all of it, " +
        "and another invented phrase makes this heading long enough for a third line at the heading's small type"

/** An invented folder name that needs more than two lines in the picker. */
private const val LONG_FOLDER: String =
    "An invented folder name that keeps going across the picker line and needs more than two lines to show all of it"

/** An invented long word with no space, which must still wrap on two lines and then end in an ellipsis. */
private const val LONG_WORD: String =
    "InventedNoSpaceWordThatHasToWrapAcrossTheWholePaneAndStillNeedsMoreThanTwoLines" +
        "AndEvenMoreLettersToMakeTheSingleWordLongEnoughToNeedAThirdLine"

/** An invented Japanese name that needs more than two lines. */
private const val LONG_JAPANESE: String =
    "夜明けの向こう側にある長い名前の曲を想像して作ったとても長い架空のタイトルです" +
        "そして長い夜が明けて新しい朝が来るまでこの曲は静かに流れ続けるでしょう"

/** An invented Arabic name that needs more than two lines. */
private const val LONG_ARABIC: String =
    "عنوان أغنية خيالي طويل جدا يحتاج إلى أكثر من سطرين لكي تظهر كل كلماته على الشاشة " +
        "وتستمر الكلمات الطويلة في السطور حتى تحتاج إلى أكثر من سطرين كاملين"

/** Slack in dp for comparing two row heights on one rendered frame. */
private const val ROW_SLACK_DP: Float = 0.6f

/** Text scale of the 200 percent case. */
private const val DOUBLE_TEXT_SCALE: Float = 2f

/** One row of the invented track list, with the given title, supporting line and library index. */
private fun rowEntry(index: Int, title: String, supportingLine: String? = null): TrackListEntry =
    TrackListEntry.RowEntry(
        TrackRowModel(
            indexInLibrary = index,
            title = title,
            supportingLine = supportingLine,
            isCurrent = false,
        ),
    )

/** Returns the text layout result the drawn node [node] reports, read from the real Compose layout. */
private fun layoutOf(node: SemanticsNode): TextLayoutResult {
    val results: MutableList<TextLayoutResult> = mutableListOf()
    node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(results)
    return results.single()
}

/** Returns every accessibility node's text below [view], which is what TalkBack is given. */
private fun accessibilityTexts(view: View): List<String> = talkBackNodes(view).flatMap { node ->
    listOfNotNull(node.info.text?.toString(), node.info.contentDescription?.toString()).filter { it.isNotEmpty() }
}

/** Matches every semantics node that draws text, used to check the fold leaves no glyph inside it. */
private val drawsText: SemanticsMatcher = SemanticsMatcher("draws text") { node ->
    node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true
}

/** Renders the real listed surfaces and asserts their two-line rules and what TalkBack hears. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class TwoLineNamesWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Returns the root Compose view, from which TalkBack's Android nodes are read. */
    private fun rootView(): View {
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** Returns the drawn bounds of the clickable row whose text includes [title]. */
    private fun rowBounds(title: String) =
        composeTestRule.onNode(hasClickAction().and(hasText(title, substring = true)))
            .getUnclippedBoundsInRoot()

    /** Shows rows in the real track list and keeps [playing] as state the case can change. */
    private fun showTrackList(entries: List<TrackListEntry>, playing: MutableState<Int?>) {
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalPlayingIndex provides playing.value) {
                    trackListPane(
                        entries = entries,
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Returns the layout of the exact text [title] drawn in the real list. */
    private fun layoutOfTitle(title: String): TextLayoutResult {
        val node = composeTestRule.onAllNodes(hasText(title), useUnmergedTree = true)
            .fetchSemanticsNodes().first { candidate ->
                candidate.config.getOrNull(SemanticsProperties.Text)?.any { part -> part.text == title } == true &&
                    candidate.config.getOrNull(SemanticsActions.GetTextLayoutResult) != null
            }
        return layoutOf(node)
    }

    /** A long song title, its long supporting line and a long subfolder heading each stop at two lines with an ellipsis. */
    @Test(timeout = CASE_LIMIT_MS)
    fun longTrackTitleSupportingLineAndHeadingTakeTwoLinesThenEllipsis() {
        val entries: List<TrackListEntry> = listOf(
            rowEntry(index = 1000, title = LONG_TITLE, supportingLine = LONG_LINE),
            TrackListEntry.HeaderEntry(name = LONG_HEADING, trackCount = 2),
            rowEntry(index = 1001, title = "Short title", supportingLine = "Short line"),
        )
        showTrackList(entries, mutableStateOf(null))
        /** Layout of the long track title. */
        val title: TextLayoutResult = layoutOfTitle(LONG_TITLE)
        assertEquals("long track title lines", 2, title.lineCount)
        assertTrue("long track title ends in an ellipsis", title.isLineEllipsized(1))
        /** Layout of the long supporting line. */
        val line: TextLayoutResult = layoutOfTitle(LONG_LINE)
        assertEquals("long supporting line lines", 2, line.lineCount)
        assertTrue("long supporting line ends in an ellipsis", line.isLineEllipsized(1))
        /** Layout of the long subfolder heading. */
        val heading: TextLayoutResult = layoutOfTitle(LONG_HEADING)
        assertEquals("long subfolder heading lines", 2, heading.lineCount)
        assertTrue("long subfolder heading ends in an ellipsis", heading.isLineEllipsized(1))
        /** Layout of the short row's title. */
        val shortTitle: TextLayoutResult = layoutOfTitle("Short title")
        assertEquals("short title stays one line", 1, shortTitle.lineCount)
        assertFalse("short title has no ellipsis", shortTitle.isLineEllipsized(0))
        /** Texts TalkBack receives under the real accessibility provider. */
        val spoken: List<String> = accessibilityTexts(rootView())
        assertEquals("TalkBack hears the long title once", 1, spoken.count { text -> text == LONG_TITLE })
        assertEquals("TalkBack hears the long supporting line once", 1, spoken.count { text -> text == LONG_LINE })
    }

    /** Japanese and Arabic names and one long word without a space all take two lines and end in an ellipsis. */
    @Test(timeout = CASE_LIMIT_MS)
    fun japaneseArabicAndOneLongWordTakeTwoLinesThenEllipsis() {
        /** Three invented rows whose names need more than two lines. */
        val entries: List<TrackListEntry> = listOf(
            rowEntry(index = 1000, title = LONG_JAPANESE),
            rowEntry(index = 1001, title = LONG_ARABIC),
            rowEntry(index = 1002, title = LONG_WORD),
        )
        showTrackList(entries, mutableStateOf(null))
        for (name in listOf(LONG_JAPANESE, LONG_ARABIC, LONG_WORD)) {
            /** Layout of this invented long name. */
            val layout: TextLayoutResult = layoutOfTitle(name)
            assertEquals("$name lines", 2, layout.lineCount)
            assertTrue("$name ends in an ellipsis", layout.isLineEllipsized(1))
        }
        /** Texts TalkBack receives under the real accessibility provider. */
        val spoken: List<String> = accessibilityTexts(rootView())
        for (name in listOf(LONG_JAPANESE, LONG_ARABIC, LONG_WORD)) {
            assertEquals("TalkBack hears $name once", 1, spoken.count { text -> text == name })
        }
    }

    /** At 200 percent text on a narrow cover screen a long song title still takes two lines and ends in an ellipsis. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun longTrackTitleStaysAtTwoLinesAtDoubleTextOnANarrowCover() {
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(LocalDensity.current.density, DOUBLE_TEXT_SCALE),
                    LocalPlayingIndex provides null,
                ) {
                    trackListPane(
                        entries = listOf(rowEntry(index = 1000, title = LONG_TITLE, supportingLine = LONG_LINE)),
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Layout of the long title at double text. */
        val title: TextLayoutResult = layoutOfTitle(LONG_TITLE)
        assertEquals("double text long title lines", 2, title.lineCount)
        assertTrue("double text long title ends in an ellipsis", title.isLineEllipsized(1))
        /** Layout of the long supporting line at double text. */
        val line: TextLayoutResult = layoutOfTitle(LONG_LINE)
        assertEquals("double text long supporting line lines", 2, line.lineCount)
        assertTrue("double text long supporting line ends in an ellipsis", line.isLineEllipsized(1))
    }

    /** A long folder name in the picker takes two lines, ends in an ellipsis and reaches TalkBack whole once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongFolderNameTakesTwoLinesThenEllipsis() {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(411.dp, 640.dp)) {
                    folderPickerPane(
                        sections = railFor(listOf(LONG_FOLDER, "Another folder")),
                        currentFolder = LONG_FOLDER,
                        onSelectFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Layout of the long folder name. */
        val layout: TextLayoutResult = layoutOfTitle(LONG_FOLDER)
        assertEquals("long folder name lines", 2, layout.lineCount)
        assertTrue("long folder name ends in an ellipsis", layout.isLineEllipsized(1))
        /** Drawn bounds of the name's target, which its visible text sizes. */
        val target = composeTestRule.onNode(hasText(LONG_FOLDER)).getUnclippedBoundsInRoot()
        /** Height in dp of the two lines the visible text occupies. */
        val twoLineHeightDp: Float = layout.size.height / composeTestRule.density.density
        assertEquals(
            "the target holds at most two lines",
            maxOf(NAME_TARGET_MIN.value, twoLineHeightDp),
            target.height.value,
            ROW_SLACK_DP,
        )
        /** Texts TalkBack receives under the real accessibility provider. */
        val spoken: List<String> = accessibilityTexts(rootView())
        assertEquals("TalkBack hears the long folder name once", 1, spoken.count { text -> text == LONG_FOLDER })
    }

    /** A long Search result name and its long folder line take two lines, end in ellipses and reach TalkBack whole. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongSearchResultNameAndFolderTakeTwoLinesThenEllipsis() {
        /** One invented search result with a long name and a long folder context. */
        val result = SearchResult(
            kind = SearchResultKind.TRACK,
            name = LONG_TITLE,
            parentContext = LONG_FOLDER,
            indexInLibrary = 1000,
            folderName = "Aster Vale",
            tier = 0,
            nameHighlights = emptyList(),
            parentHighlights = emptyList(),
        )
        composeTestRule.setContent {
            MaterialTheme {
                searchPage(
                    creaseWidthPx = null,
                    state = SearchState.Results(items = listOf(result), truncated = false),
                    query = "invented",
                    onQueryChange = { },
                    onBack = { },
                    onClear = { },
                    onOpenResult = { },
                    currentTrackIndex = null,
                    deck = { Box(modifier = Modifier) },
                )
            }
        }
        composeTestRule.waitForIdle()
        /** Layout of the long result name. */
        val name: TextLayoutResult = layoutOfTitle(LONG_TITLE)
        assertEquals("long result name lines", 2, name.lineCount)
        assertTrue("long result name ends in an ellipsis", name.isLineEllipsized(1))
        /** Layout of the long result folder line. */
        val folder: TextLayoutResult = layoutOfTitle(LONG_FOLDER)
        assertEquals("long result folder lines", 2, folder.lineCount)
        assertTrue("long result folder ends in an ellipsis", folder.isLineEllipsized(1))
        /** Texts TalkBack receives under the real accessibility provider. */
        val spoken: List<String> = accessibilityTexts(rootView())
        assertEquals("TalkBack hears the long result name once", 1, spoken.count { text -> text == LONG_TITLE })
        assertEquals("TalkBack hears the long result folder once", 1, spoken.count { text -> text == LONG_FOLDER })
    }

    /** The template editor's preview title and supporting line take two lines and then an ellipsis. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorPreviewTakesTwoLinesThenEllipsis() {
        /** One invented library track with a long title. */
        val track = PlayingTrackFields(
            track = TrackFields(
                title = LONG_TITLE,
                file = "invented",
                ext = "flac",
                folder = "Aster Vale",
                path = "Aster Vale/invented.flac",
                len = 200.0,
                peak = "−1.0 dBTP",
            ),
            placeInFolder = 1,
            tracksInFolder = 2,
        )
        /** Editor state whose literal supporting line is long enough to need more than two lines. */
        val state: TemplateEditorState = TemplateEditorState.initial(listOf(track)).withEdit(
            TemplateEditorEdit(text = LONG_LINE, selectionStart = LONG_LINE.length, selectionEnd = LONG_LINE.length),
        )
        /** Actions none of the rendered cases press. */
        val actions = TemplateEditorActions(
            onEdit = { },
            onFocusChanged = { },
            onInsertField = { },
            onReset = { },
            onBack = { },
        )
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(411.dp, 800.dp)) {
                    templateEditor(state = state, actions = actions, embedded = true, fold = flatCrease())
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Layout of the preview title, the topmost drawn node carrying the long title. */
        val titleNode = composeTestRule.onAllNodes(hasText(LONG_TITLE), useUnmergedTree = true)
            .fetchSemanticsNodes().minBy { node -> node.boundsInRoot.top }
        val title: TextLayoutResult = layoutOf(titleNode)
        assertEquals("preview title lines", 2, title.lineCount)
        assertTrue(
            "preview title ends in an ellipsis",
            title.layoutInput.text.text.substring(title.getLineStart(1), title.getLineEnd(1)).trimEnd().endsWith("…"),
        )
        /** Layout of the preview supporting line, the topmost drawn node carrying that text. */
        val supportingNode = composeTestRule.onAllNodes(hasText(LONG_LINE), useUnmergedTree = true)
            .fetchSemanticsNodes().minBy { node -> node.boundsInRoot.top }
        val supporting: TextLayoutResult = layoutOf(supportingNode)
        assertEquals("preview supporting line lines", 2, supporting.lineCount)
        assertTrue(
            "preview supporting line ends in an ellipsis",
            supporting.layoutInput.text.text.substring(supporting.getLineStart(1), supporting.getLineEnd(1)).trimEnd()
                .endsWith("…"),
        )
        /** Texts TalkBack receives for the preview row, which keep the whole names. */
        val spoken: List<String> = accessibilityTexts(rootView())
        assertTrue("TalkBack hears the long preview title whole", spoken.contains(LONG_TITLE))
        assertTrue("TalkBack hears the long preview supporting line whole", spoken.contains(LONG_LINE))
    }

    /** A track list of mixed-height rows still opens on the playing row and a reveal still lands on it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun mixedHeightRowsOpenAtThePlayingRowAndRevealLandsOnIt() {
        /** Sixty invented rows of different heights. */
        val entries: List<TrackListEntry> = (0 until 60).map { at ->
            when {
                at % 7 == 0 -> rowEntry(index = libraryIndexOf(at), title = LONG_TITLE + " $at", supportingLine = LONG_LINE)
                at % 5 == 0 -> rowEntry(index = libraryIndexOf(at), title = titleOf(at), supportingLine = LONG_LINE)
                at % 3 == 0 -> rowEntry(index = libraryIndexOf(at), title = LONG_TITLE + " $at")
                else -> rowEntry(index = libraryIndexOf(at), title = titleOf(at), supportingLine = "mp3")
            }
        }
        /** Playing library index, which the reveal case changes after the list opens at its top. */
        val playing = mutableStateOf<Int?>(null)
        /** Reveal count the host bumps to jump to the playing row. */
        val reveal = mutableStateOf(0)
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalPlayingIndex provides playing.value,
                    HostKeyLocalReveal provides reveal.value,
                    HostKeyLocalRevealFolder provides 0,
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
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(titleOf(1)).assertIsDisplayed()
        val target: Int = libraryIndexOf(41)
        composeTestRule.runOnIdle { playing.value = target }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { reveal.value += 1 }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasText(titleOf(41))).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.onNodeWithText(titleOf(41)).assertIsDisplayed()
    }

    /** Opening a page of mixed-height rows with track 41 playing shows that row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun mixedHeightRowsOpenOnThePlayingRow() {
        /** Sixty invented rows, every other one with a two-line title and supporting line. */
        val entries: List<TrackListEntry> = (0 until 60).map { at ->
            if (at % 2 == 0) {
                rowEntry(index = libraryIndexOf(at), title = LONG_TITLE + " $at", supportingLine = LONG_LINE)
            } else {
                rowEntry(index = libraryIndexOf(at), title = titleOf(at), supportingLine = "mp3")
            }
        }
        showTrackList(entries, mutableStateOf(libraryIndexOf(41)))
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasText(titleOf(41))).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.onNodeWithText(titleOf(41)).assertIsDisplayed()
        composeTestRule.onNodeWithText(titleOf(1)).assertDoesNotExist()
    }

    /** A two-line row crossed by the fold hops whole below the band, with no text left inside it. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w400dp-h800dp-mdpi")
    fun twoLineRowsHopTheFoldWhole() {
        /** Band the case hands the list after measuring a row's title. */
        val band = mutableStateOf<TabletopBand?>(null)
        /** Rows of the page, with long names on the first rows. */
        val entries: List<TrackListEntry> = (0 until 8).map { at ->
            val title = if (at < 3) LONG_TITLE + " $at" else titleOf(at)
            rowEntry(index = libraryIndexOf(at), title = title, supportingLine = LONG_LINE)
        }
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTabletopBand provides band.value,
                    LocalPlayingIndex provides null,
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
        composeTestRule.waitForIdle()
        /** Bounds of the second row's title before the band arrives. */
        val titleBefore = composeTestRule.onNodeWithText(LONG_TITLE + " 1", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Bounds of the second row's box before the band arrives. */
        val rowBefore = rowBounds(LONG_TITLE + " 1")
        /** Band covering that title. */
        val cut = TabletopBand(topPx = titleBefore.top.value.toInt(), bottomPx = titleBefore.bottom.value.toInt())
        composeTestRule.runOnIdle { band.value = cut }
        composeTestRule.waitForIdle()
        /** Bounds of the second row's title after the hop. */
        val titleAfter = composeTestRule.onNodeWithText(LONG_TITLE + " 1", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertTrue(
            "the row moved below the band: title top ${titleAfter.top.value} band bottom ${cut.bottomPx}",
            titleAfter.top.value >= cut.bottomPx - ROW_SLACK_DP,
        )
        /** Bounds of the row's box after the hop. */
        val rowAfter = rowBounds(LONG_TITLE + " 1")
        assertEquals(
            "the row's box moved by the same distance as its title",
            titleAfter.top.value - titleBefore.top.value,
            rowAfter.top.value - rowBefore.top.value,
            ROW_SLACK_DP,
        )
        assertTrue(
            "the title stays inside its own row's box",
            rowAfter.top.value <= titleAfter.top.value && titleAfter.bottom.value <= rowAfter.bottom.value,
        )
        /** Bounds of every text node that still touches the band. */
        val inside = composeTestRule.onAllNodes(drawsText, useUnmergedTree = true)
            .fetchSemanticsNodes().map { node -> node.boundsInRoot }
            .filter { bounds -> bounds.height > 0f && bounds.top < cut.bottomPx && bounds.bottom > cut.topPx }
        assertTrue("no text remains inside the hinge band: $inside", inside.isEmpty())
    }

    /** A row keeps its exact height and line break when its song starts and its title takes the turned-bold style. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRowKeepsItsHeightAndLineBreakWhenItsSongStarts() {
        /** Playing library index, null before the song starts. */
        val playing = mutableStateOf<Int?>(null)
        composeTestRule.setContent {
            MaterialTheme {
                /** Measures text in the same style the list draws it. */
                val measurer: TextMeasurer = rememberTextMeasurer()
                /** Plain body large style of a row title. */
                val plain: TextStyle = MaterialTheme.typography.bodyLarge
                /** Bold style a playing row title takes until the font changes its grade. */
                val bold: TextStyle = plain.copy(fontWeight = FontWeight.Bold)
                /** Width in pixels of the row title column at the test's density. */
                val availablePx: Float = with(LocalDensity.current) { (411f - 32f).dp.toPx() }
                /** One long word whose plain width fits one line and whose bold width wraps to a second line. */
                val title: String = remember(measurer, plain, bold, availablePx) {
                    (24..200).map { count -> "i".repeat(count) }.firstOrNull { candidate ->
                        measurer.measure(candidate, plain).size.width <= availablePx &&
                            measurer.measure(candidate, bold).size.width > availablePx
                    } ?: error("no title width fits one plain line and wraps its bold line at $availablePx px")
                }
                /** The one row whose title the case observes. */
                val entries = listOf(rowEntry(index = 1000, title = title, supportingLine = "mp3"))
                CompositionLocalProvider(LocalPlayingIndex provides playing.value) {
                    trackListPane(
                        entries = entries,
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Bounds of the row before it becomes the playing row. */
        val before = rowBounds("ii")
        /** Title layout before it becomes the playing row. */
        val layoutBefore = layoutOfTitleOfRow()
        /** Line endings of the title before it becomes the playing row. */
        val endsBefore: List<Int> = (0 until layoutBefore.lineCount).map { line -> layoutBefore.getLineEnd(line) }
        composeTestRule.runOnIdle { playing.value = 1000 }
        composeTestRule.waitForIdle()
        /** Bounds of the row once it is the playing row. */
        val after = rowBounds("ii")
        /** Title layout once it is the playing row. */
        val layoutAfter = layoutOfTitleOfRow()
        /** Line endings of the title once it is the playing row. */
        val endsAfter: List<Int> = (0 until layoutAfter.lineCount).map { line -> layoutAfter.getLineEnd(line) }
        assertEquals("row height when the song starts", before.height.value, after.height.value, ROW_SLACK_DP)
        assertEquals("title line breaks when the song starts", endsBefore, endsAfter)
    }

    /** Returns the layout of the one long drawn title in the list the current case rendered. */
    private fun layoutOfTitleOfRow(): TextLayoutResult {
        val node = composeTestRule.onAllNodes(hasText("ii", substring = true), useUnmergedTree = true)
            .fetchSemanticsNodes().first { candidate ->
                candidate.config.getOrNull(SemanticsActions.GetTextLayoutResult) != null &&
                    candidate.config.getOrNull(SemanticsProperties.Text)?.any { part -> part.text.startsWith("ii") } == true
            }
        return layoutOf(node)
    }
}
