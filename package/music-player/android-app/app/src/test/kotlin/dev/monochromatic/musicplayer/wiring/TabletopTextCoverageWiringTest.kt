// Wiring cases of E3's row hop on every text surface the hinge band crosses, rendered for real under Robolectric: the
// Search results, the Search status block, the Settings form and the template editor each move the text the band would cut below it, and no text box is left inside the band.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach the real surfaces, the composition local they read and the states they draw.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.TemplateEditorActions
import dev.monochromatic.musicplayer.templateEditorFieldDividerTag
import dev.monochromatic.musicplayer.templateEditorFieldValueText
import dev.monochromatic.musicplayer.templateEditorPreviewDividerTag
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FoldReading
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.searchPage
import dev.monochromatic.musicplayer.settingsPageContent
import dev.monochromatic.musicplayer.templateEditor
import kotlin.math.abs
import kotlin.math.roundToInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val SURFACE_QUALIFIER` sizes every rendered surface.
// Why:      At one physical pixel per dp a band's pixels are the dp the case reads from a node, so no conversion hides
//           a mistake between the two.
//
// In TS you'd write (pseudocode):
// ```ts
// const SURFACE_QUALIFIER = "w400dp-h800dp-mdpi";
// ```
/** Device qualifiers of the rendered surface: 400 dp wide, 800 dp tall, one physical pixel per dp. */
private const val SURFACE_QUALIFIER = "w400dp-h800dp-mdpi"

// What:     `private const val HOP_FLOOR_PX: Int = 110` is the crease floor the player screen widens a band by.
// Why:      The screen widens every band it is handed to the project's physical floor (E2, D110), so a case that
//           places a band must hand over the widened one the surfaces really see, or it would test another band.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOP_FLOOR_PX = 110;
// ```
/** Total height in pixels of the band the text keeps out of, which is the crease floor of D110. */
private const val HOP_FLOOR_PX: Int = 110


// What:     `private fun inventedResult(name, index)` builds one invented Search result.
// Why:      No name in these cases comes from a real library, and each result needs a key of its own in the list.
//
// In TS you'd write (pseudocode):
// ```ts
// const inventedResult = (name, index) => ({ kind: "track", name, indexInLibrary: index, ... });
// ```
/** One invented track result with the given name, at the given library index. */
private fun inventedResult(name: String, index: Int): SearchResult = SearchResult(
    kind = SearchResultKind.TRACK,
    name = name,
    parentContext = null,
    indexInLibrary = index,
    folderName = null,
    tier = 0,
    nameHighlights = emptyList(),
    parentHighlights = emptyList(),
)

// What:     `class TabletopTextCoverageWiringTest` holds one case for each text surface the band crosses.
// Why:      E3's rule reached the track list, the folder grid, the rail and the deck; every other surface that draws text
//           in the tabletop window is pinned here, so a surface that stops hopping fails its own case.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("tabletop text coverage", () => { /* one case per surface */ });
// ```
/** Renders each text surface with a tabletop hinge band and reads the text boxes back. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = SURFACE_QUALIFIER)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TabletopTextCoverageWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Scheme whose canvas and ink are far apart, so a captured pixel says whether it is a glyph. */
    private val scheme = lightColorScheme(
        primary = Color(0xFFFF0000),
        onPrimary = Color(0xFF0000FF),
        surface = Color(0xFFFFFFFF),
        onSurface = Color(0xFF000000),
        onSurfaceVariant = Color(0xFF333333),
    )

    /** Every node in the tree that draws text, as a matcher over the semantics tree. */
    private val textNodes: SemanticsMatcher = SemanticsMatcher("draws text") { node ->
        node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true
    }

    /** Bounds in the root, in the root's own pixels, of every text node the surface drew. */
    private fun textBoxes(): List<Rect> = composeTestRule
        .onAllNodes(textNodes, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .map { node -> node.boundsInRoot }

    /** Bounds in the root of one text node of a clickable field row. */
    private fun fieldRowTextBounds(text: String): Rect = composeTestRule
        .onAllNodes(hasText(text).and(hasAnyAncestor(hasClickAction())), useUnmergedTree = true)[0]
        .fetchSemanticsNode().boundsInRoot

    /** Bounds in the root of the node carrying [tag]. */
    private fun taggedBounds(tag: String): Rect = composeTestRule
        .onNodeWithTag(tag, useUnmergedTree = true)
        .fetchSemanticsNode().boundsInRoot

    /** Whether a text box would be cut by [band], in the root's pixels. */
    private fun Rect.touches(band: TabletopBand): Boolean = bottom > band.topPx && top < band.bottomPx

    /** The text boxes the band would cut right now, which a case reads as its own control. */
    private fun boxesIn(band: TabletopBand): List<Rect> = textBoxes().filter { box -> box.touches(band) }

    /** Every text box in the tree, each with the words it carries. */
    private fun allTextEntries(): List<Pair<Rect, String>> = composeTestRule
        .onAllNodes(textNodes, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .map { node ->
            val results = ArrayList<androidx.compose.ui.text.TextLayoutResult>()
            val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            val taken = action?.invoke(results) == true
            val first = if (taken) results.firstOrNull() else null
            val info = first?.let { layout ->
                val input = layout.layoutInput
                "font=${input.style.fontSize} range=${input.style.fontFamily} density=${input.density.density}/${input.density.fontScale} layout=${layout.size.width}x${layout.size.height} text=${input.text.text}"
            }
            node.boundsInRoot to (node.config.getOrNull(SemanticsProperties.Text)
                ?.joinToString(separator = "|") { item -> item.text }.orEmpty() + " [$info]")
        }

    /** The text boxes the band would cut right now, each with the words it carries. */
    private fun textEntriesIn(band: TabletopBand): List<Pair<Rect, String>> =
        allTextEntries().filter { (box, _) -> box.touches(band) }

    /** The band a surface sees: [text]'s own box widened to the crease floor around its middle (E2, D110). */
    private fun dodgedBandOver(text: Rect): TabletopBand {
        /** Middle of the text's box, which the floor is shared around. */
        val centre: Int = ((text.top + text.bottom) / 2f).roundToInt()
        /** Half of the taller of the floor and the text's own height. */
        val half: Int = maxOf(HOP_FLOOR_PX, (text.bottom - text.top).roundToInt()) / 2
        return TabletopBand(topPx = centre - half, bottomPx = centre + half)
    }

    /** Hands the surface [band] after it has laid its content out, and waits for the frames that follow to compose. */
    private fun handOver(band: MutableState<TabletopBand?>, next: TabletopBand?) {
        composeTestRule.runOnIdle { band.value = next }
        composeTestRule.waitForIdle()
    }

    /** Draws [content] under the composition local the player screen provides, with the band the case can change. */
    private fun show(band: MutableState<TabletopBand?>, content: @Composable () -> Unit) {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = scheme) {
                CompositionLocalProvider(LocalTabletopBand provides band.value) {
                    Box(modifier = Modifier.fillMaxSize().background(color = scheme.surface)) { content() }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Draws the real Search page over invented results, and hands the band to the page's own composition local. */
    private fun showSearchResults(band: MutableState<TabletopBand?>) {
        /** Eight invented results, which fill more than the pane so the list scrolls. */
        val items: List<SearchResult> = (1..8).map { index -> inventedResult(name = "Song $index", index = index) }
        show(band = band) {
            searchPage(
                creaseWidthPx = null,
                state = SearchState.Results(items = items, truncated = false),
                query = "song",
                onQueryChange = { },
                onBack = { },
                onClear = { },
                onOpenResult = { },
                currentTrackIndex = null,
                deck = { },
                modifier = Modifier.fillMaxSize(),
            )
        }
    }

    /** The highest text box of the surface that the band would cut, which is the box the case measures against. */
    private fun crossingBox(band: TabletopBand): Rect = boxesIn(band = band).minBy { box -> box.top }

    /** Asserts no text box is left inside [band] once the surface has taken the band. */
    private fun assertNoTextIn(band: TabletopBand) {
        /** Every text box still cut by the band, which must be none. */
        val left: List<Pair<Rect, String>> = textEntriesIn(band = band)
        assertEquals(
            "text boxes left inside the band ${band.topPx}..${band.bottomPx}: $left; all: ${allTextEntries()}",
            0,
            left.size,
        )
    }

    // What:     `theSearchResultListHopsTheResultTheBandCuts` is the surface the gallery's frame found on the band.
    // Why:      The README gallery's tabletop frame showed the title of "02 Lantern Keeper" on the hinge; the case pins
    //           that the result the band would cut now comes to rest below it and no result's text stays in the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("search results hop", () => { render(results); const box = crossing(); const band = dodged(box);
    //   expect(crossing().length).toBeGreaterThan(0); handOver(band); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The result the band would cut rests below it, and no result's text is left on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchResultListHopsTheResultTheBandCuts() {
        /** Band the case hands the page after measuring, or null while no band is in the window. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        showSearchResults(band = band)
        /** The band over the third result's text, widened to the floor as the player screen widens it. */
        val cut: TabletopBand = dodgedBandOver(text = textBoxes()[2])
        /** Text boxes the band would cut before it arrives, which must be more than none. */
        val control: List<Rect> = boxesIn(band = cut)
        assertTrue("control: the band cuts ${control.size} text boxes before it arrives", control.isNotEmpty())
        handOver(band = band, next = cut)
        assertEquals("no result's text is left inside the band", 0, boxesIn(band = cut).size)
        /** Every text box drawn after the hop. */
        val after: List<Rect> = textBoxes()
        assertTrue("the results still draw text after the hop", after.isNotEmpty())
        assertTrue(
            "the crossing result's text rests on the band's bottom edge",
            after.any { box -> abs(box.top - cut.bottomPx.toFloat()) <= 1f },
        )
    }

    // What:     `theSearchStatusBlockHopsItsOwnLine` covers the empty and no-match panes of the Search page.
    // Why:      Those panes draw a headline and a support line, and a headline on the fold is the same defect the
    //           results had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("search status hops", () => { render(<Search noMatch />); handOver(dodged(title)); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The no-match headline the band would cut comes to rest below it, and no line stays on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchStatusBlockHopsItsOwnLine() {
        /** Band the case hands the page after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(band = band) {
            searchPage(
                creaseWidthPx = null,
                state = SearchState.NoMatch(query = "zzz"),
                query = "zzz",
                onQueryChange = { },
                onBack = { },
                onClear = { },
                onOpenResult = { },
                currentTrackIndex = null,
                deck = { },
                modifier = Modifier.fillMaxSize(),
            )
        }
        /** The band over the status headline, which is the first text the block draws, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = textBoxes().first())
        assertTrue("control: the band cuts a status line", boxesIn(band = cut).isNotEmpty())
        handOver(band = band, next = cut)
        assertNoTextIn(band = cut)
    }

    // What:     `theSettingsFormHopsTheRowTheBandCuts` covers the Settings page and its wide form, which share a form.
    // Why:      Settings draws headings and rows down the middle of a half-opened window, so the band crosses it; a row
    //           whose text it cuts must come to rest below the band with the rows after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("settings hops", () => { render(<Settings />); handOver(dodged(row)); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The Settings row the band would cut moves below it, and no heading or row's text stays on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsFormHopsTheRowTheBandCuts() {
        /** Band the case hands the page after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        /** Fold report the generated page reads, which carries the same hinge band. */
        val fold: MutableState<CreaseState> = mutableStateOf(flatCrease())
        /** Template lines the rows show, one invented line per template. */
        val lines: Map<TemplateKind, String> = TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }
        show(band = band) {
            settingsPageContent(
                templateLines = lines,
                autoPlayOnSelect = false,
                onToggleAutoPlay = { },
                onBack = { },
                onOpenTemplate = { },
                onOpenLicenses = { },
                onOpenPermissions = { },
                trackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
                deviceMemoryMb = 2048,
                modifier = Modifier.fillMaxSize(),
                fold = fold.value,
            )
        }
        /** The band over the text box in the middle of the form, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = textBoxes()[2])
        assertTrue("control: the band cuts a Settings text", boxesIn(band = cut).isNotEmpty())
        composeTestRule.runOnIdle {
            band.value = cut
            fold.value = CreaseState(
                present = false,
                reportedWidthPx = 0f,
                fold = null,
                source = CreaseSource.FOLDING_FEATURE,
                tabletopBand = cut,
                horizontalFold = FoldReading(
                    vertical = false,
                    separating = true,
                    occluding = false,
                    leftPx = 0,
                    rightPx = 400,
                    topPx = cut.topPx,
                    bottomPx = cut.bottomPx,
                ),
            )
        }
        composeTestRule.waitForIdle()
        assertNoTextIn(band = cut)
    }

    // What:     `theTemplateEditorHopsTheBlockTheBandCuts` covers the editor page and the wide form's right pane.
    // Why:      The editor scrolls headings, preview rows, its field and its field rows past the fold, so each of them is
    //           a block that must come to rest below the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("template editor hops", () => { render(<Editor />); handOver(dodged(row)); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The editor block the band would cut moves below it, and no block's text stays on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorHopsTheBlockTheBandCuts() {
        /** Band the case hands the editor after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        show(band = band) {
            templateEditor(
                state = TemplateEditorState.initial(emptyList()),
                actions = TemplateEditorActions(
                    onEdit = { },
                    onFocusChanged = { },
                    onInsertField = { },
                    onReset = { },
                    onBack = { },
                ),
                embedded = true,
            )
        }
        /** The band over a text box in the middle of the editor, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = textBoxes()[2])
        assertTrue("control: the band cuts an editor text", boxesIn(band = cut).isNotEmpty())
        handOver(band = band, next = cut)
        assertNoTextIn(band = cut)
    }

    /** The divider after a field row hops with the row, so its bounds lie below the row's texts. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorFieldDividerFollowsItsRow() {
        /** Band the case hands the editor after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        /** The editor state whose first field row the band crosses. */
        val state = TemplateEditorState.initial(emptyList())
        show(band = band) {
            templateEditor(
                state = state,
                actions = TemplateEditorActions(
                    onEdit = { },
                    onFocusChanged = { },
                    onInsertField = { },
                    onReset = { },
                    onBack = { },
                ),
                embedded = true,
            )
        }
        /** The field row whose divider this case follows. */
        val field = state.fields.first()
        /** Position of that field row among the editor's field entries. */
        val fieldIndex: Int = state.fields.indexOf(field)
        /** The value text the row shows under its label. */
        val valueText: String = templateEditorFieldValueText(field.value)
        /** The band over the row's label, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = fieldRowTextBounds(text = field.label))
        assertTrue("control: the band cuts the field row's text", boxesIn(band = cut).isNotEmpty())
        handOver(band = band, next = cut)
        /** Bounds of the row's label after the hop. */
        val label: Rect = fieldRowTextBounds(text = field.label)
        /** Bounds of the row's value line after the hop. */
        val value: Rect = fieldRowTextBounds(text = valueText)
        /** Bounds of the row's insert call after the hop. */
        val insert: Rect = fieldRowTextBounds(text = field.insert)
        /** Lowest edge of the row's texts after the hop. */
        val textsBottom: Float = maxOf(label.bottom, value.bottom, insert.bottom)
        /** Bounds of the divider after the row. */
        val divider: Rect = taggedBounds(tag = templateEditorFieldDividerTag(index = fieldIndex))
        assertTrue(
            "the divider after ${field.label} starts at ${divider.top}, above its row's texts ending at $textsBottom",
            divider.top >= textsBottom - 1f,
        )
    }

    /** The divider after a preview row hops with the row, so its bounds lie below the row's texts. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorPreviewDividerFollowsItsRow() {
        /** Band the case hands the editor after measuring. */
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        /** The editor state whose first preview row the band crosses. */
        val state = TemplateEditorState.initial(emptyList())
        show(band = band) {
            templateEditor(
                state = state,
                actions = TemplateEditorActions(
                    onEdit = { },
                    onFocusChanged = { },
                    onInsertField = { },
                    onReset = { },
                    onBack = { },
                ),
                embedded = true,
            )
        }
        /** The preview row whose divider this case follows. */
        val row = state.previewRows.first()
        /** Position of that preview row among the editor's preview rows. */
        val rowIndex: Int = state.previewRows.indexOf(row)
        /** Bounds of the preview row's title, which is the topmost node with that text. */
        val titleBounds: Rect = composeTestRule
            .onAllNodes(hasText(row.title), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .minBy { node -> node.boundsInRoot.top }.boundsInRoot
        /** The band over the row's title, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = titleBounds)
        assertTrue("control: the band cuts the preview row's text", boxesIn(band = cut).isNotEmpty())
        handOver(band = band, next = cut)
        /** Bounds of the row's title after the hop. */
        val title: Rect = composeTestRule
            .onAllNodes(hasText(row.title), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .minBy { node -> node.boundsInRoot.top }.boundsInRoot
        /** Bounds of the row's supporting line after the hop. */
        val supporting: Rect = composeTestRule
            .onAllNodes(hasText(row.supporting), useUnmergedTree = true)[0]
            .fetchSemanticsNode().boundsInRoot
        /** Lowest edge of the row's texts after the hop. */
        val textsBottom: Float = maxOf(title.bottom, supporting.bottom)
        /** Bounds of the divider after the row. */
        val divider: Rect = taggedBounds(tag = templateEditorPreviewDividerTag(index = rowIndex))
        assertTrue(
            "the divider after ${row.title} starts at ${divider.top}, above its row's texts ending at $textsBottom",
            divider.top >= textsBottom - 1f,
        )
    }

}
