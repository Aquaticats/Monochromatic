// Wiring cases of E3's row hop on every text surface the hinge band crosses, rendered for real under Robolectric: the
// Settings form and the template editor each move the text the band would cut below it, and no text box is left inside
// the band. The generated Search page's own fold hop is checked in SearchPageInTheAppWiringTest.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host and read the text boxes the generated window draws.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android's `Rect` types the bounds of the horizontal folding feature the platform reports.
// Why:      The host reads a real WindowLayoutInfo and draws its rows clear of the hinge band.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "android/graphics";
// ```
import android.graphics.Rect as AndroidRect

// What:     Android's context lets the case save the default templates before the host reads them.
// Why:      The editor opens the real Track rows template the host loaded from the store.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     Compose's state flow carries the window layout reports the host's crease detector collects.
// Why:      The case hands over a fold after measuring the surface, as a real hinge changing posture does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MutableStateFlow } from "kotlinx/coroutines/flow";
// ```
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow

// What:     `androidx.window.layout` reports the folding features the host reads.
// Why:      The test sends a real horizontal FoldingFeature through the platform tracker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FoldingFeature, WindowInfoTracker, WindowInfoTrackerDecorator, WindowLayoutInfo } from "@androidx/window/layout";
// ```
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo

// What:     Compose's matchers, tags and clicks find the text and rows the case measures.
// Why:      The cases act on the real window as a listener does and read drawn bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasAnyAncestor, hasClickAction, hasContentDescription, hasTestTag, hasText } from "compose/ui/test";
// ```
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsMatcher
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo

// What:     The app imports name the real host, fake engine, stored templates and editor model.
// Why:      The cases render the real window and measure the surfaces it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SessionStore, SweepProgress,
//          playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TEMPLATE_FIELD_NO_VALUE_TEXT
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.roundToInt

// What:     JUnit imports register the rule, assertions, reset hooks and the Robolectric configuration.
// Why:      Each case runs the real Compose host on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { After, Before, Assert, Rule, Test, RunWith, Config } from "junit";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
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

// What:     `private const val SURFACE_WIDTH_PX: Int = 400` is the width of the rendered surface in pixels.
// Why:      the invented horizontal fold spans the whole surface, so its right edge is that width.
//
// In TS you'd write (pseudocode):
// ```ts
// const SURFACE_WIDTH_PX = 400;
// ```
/** Width in pixels of the rendered surface, which [SURFACE_QUALIFIER] sets at one pixel per dp. */
private const val SURFACE_WIDTH_PX: Int = 400

// What:     `private const val HOP_FLOOR_PX: Int = 110` is the crease floor the player screen widens a band by.
// Why:      the screen widens every band it is handed to the project's physical floor (E2, D110), so a case that
//           places a band must hand over the widened one the surfaces really see, or it would test another band.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOP_FLOOR_PX = 110;
// ```
/** Total height in pixels of the band the text keeps out of, which is the crease floor of D110. */
private const val HOP_FLOOR_PX: Int = 110

// What:     `class TabletopTextCoverageWiringTest` holds one case for each text surface the band crosses.
// Why:      E3's rule reached the track list, the folder grid, the rail and the deck; every other surface that draws text
//           in the tabletop window is pinned here, so a surface that stops hopping fails its own case.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("tabletop text coverage", () => { /* one case per surface */ });
// ```
/** Renders each text surface in the generated window with a tabletop hinge band and reads the text boxes back. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = SURFACE_QUALIFIER)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TabletopTextCoverageWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose stored templates the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts each case with the default templates and an idle sweep. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.TRACK_ROWS,
            text = TemplateKind.TRACK_ROWS.defaultTemplate,
        )
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.PLAYING_TRACK,
            text = TemplateKind.PLAYING_TRACK.defaultTemplate,
        )
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Restores the platform fold tracker after each case. */
    @After
    fun tearDown() {
        WindowInfoTracker.reset()
    }

    /** Every node in the tree that draws text, as a matcher over the semantics tree. */
    private val textNodes: SemanticsMatcher = SemanticsMatcher("draws text") { node ->
        node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true
    }

    /** Bounds in the root, in the root's own pixels, of every placed text node the surface drew. */
    private fun textBoxes(): List<Rect> = composeTestRule
        .onAllNodes(textNodes, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .filter { node -> node.layoutInfo.isPlaced }
        .map { node -> node.boundsInRoot }
        .filter { box -> box.width > 0f && box.height > 0f }

    /** Bounds in the root of one text node inside a field row. */
    private fun fieldRowTextBounds(text: String): Rect = composeTestRule
        .onAllNodes(hasText(text).and(hasAnyAncestor(hasTestTag("field-row"))), useUnmergedTree = true)[0]
        .fetchSemanticsNode().boundsInRoot

    /** Bounds in the root of the [index]th placed node carrying [tag]. */
    private fun taggedBoundsAt(tag: String, index: Int): Rect = composeTestRule
        .onAllNodesWithTag(tag, useUnmergedTree = true)[index]
        .fetchSemanticsNode().boundsInRoot

    /** The topmost placed node carrying [text] in the semantics tree, as its bounds in the root. */
    private fun topmostTextBounds(text: String): Rect = composeTestRule
        .onAllNodes(hasText(text), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .filter { node -> node.layoutInfo.isPlaced && node.boundsInRoot.height > 0f }
        .minBy { node -> node.boundsInRoot.top }.boundsInRoot

    /** Whether a text box would be cut by [band], in the root's pixels. */
    private fun Rect.touches(band: TabletopBand): Boolean = bottom > band.topPx && top < band.bottomPx

    /** The text boxes the band would cut right now, which a case reads as its own control. */
    private fun boxesIn(band: TabletopBand): List<Rect> = textBoxes().filter { box -> box.touches(band) }

    /** The band a surface sees: [text]'s own box widened to the crease floor around its middle (E2, D110). */
    private fun dodgedBandOver(text: Rect): TabletopBand {
        /** Middle of the text's box, which the floor is shared around. */
        val centre: Int = ((text.top + text.bottom) / 2f).roundToInt()
        /** Half of the taller of the floor and the text's own height. */
        val half: Int = maxOf(HOP_FLOOR_PX, (text.bottom - text.top).roundToInt()) / 2
        return TabletopBand(topPx = centre - half, bottomPx = centre + half)
    }

    /** Makes the window report a horizontal separating fold across [band], or none when [band] is null. */
    private fun reportFold(reports: MutableStateFlow<WindowLayoutInfo>, band: TabletopBand?) {
        if (band == null) {
            reports.value = WindowLayoutInfo(emptyList())
            return
        }
        /** Horizontal fold the platform reports across the window at the band. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, band.topPx, SURFACE_WIDTH_PX, band.bottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
    }

    /** Makes the host's crease detector read [reports] from the platform tracker. */
    private fun trackFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** Shows the real host with [reports] as the platform fold stream and waits for its first frames. */
    private fun showHost(reports: MutableStateFlow<WindowLayoutInfo>) {
        trackFolds(reports)
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = PlayerController(ReportingAudioEngine()),
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Hands [band] to the window through the fold report and waits for the frames that follow to compose. */
    private fun handOver(reports: MutableStateFlow<WindowLayoutInfo>, band: TabletopBand) {
        composeTestRule.runOnIdle { reportFold(reports, band) }
        composeTestRule.waitForIdle()
    }

    /** Asserts no text box is left inside [band] once the surface has taken the band. */
    private fun assertNoTextIn(band: TabletopBand) {
        /** Every text box still cut by the band, which must be none. */
        val left: List<Rect> = boxesIn(band = band)
        assertEquals("text boxes left inside the band: $left", 0, left.size)
    }

    /** Opens Settings and then the Track rows template page in the real host. */
    private fun openTrackRows() {
        composeTestRule.openSettings()
        composeTestRule.onNode(
            hasContentDescription("Track rows", substring = true) and hasClickAction(),
            useUnmergedTree = true,
        ).performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    // What:     `theSettingsFormHopsTheRowTheBandCuts` covers the Settings page and its wide form, which share a form.
    // Why:      Settings draws headings and rows down the middle of a half-opened window, so the band crosses it; a row
    //           whose text it cuts must come to rest below the band with the rows after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("settings hops", () => { render(host); openSettings(); handOver(dodged(row)); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The Settings row the band would cut moves below it, and no heading or row's text stays on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsFormHopsTheRowTheBandCuts() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        showHost(reports)
        composeTestRule.openSettings()
        /** The band over the Playback heading in the middle of the form, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = topmostTextBounds("Playback"))
        assertTrue("control: the band cuts a Settings text", boxesIn(band = cut).isNotEmpty())
        handOver(reports = reports, band = cut)
        assertNoTextIn(band = cut)
    }

    // What:     `theTemplateEditorHopsTheBlockTheBandCuts` covers the editor page and the wide form's right pane.
    // Why:      The editor scrolls headings, preview rows, its field and its field rows past the fold, so each of them is
    //           a block that must come to rest below the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("template editor hops", () => { render(host); openEditor(); handOver(dodged(row)); expect(boxesIn(band)).toEqual([]); });
    // ```
    /** The editor block the band would cut moves below it, and no block's text stays on the band. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorHopsTheBlockTheBandCuts() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        showHost(reports)
        openTrackRows()
        /** The band over the Fields heading in the middle of the editor, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = topmostTextBounds("Fields"))
        assertTrue("control: the band cuts an editor text", boxesIn(band = cut).isNotEmpty())
        handOver(reports = reports, band = cut)
        assertNoTextIn(band = cut)
    }

    /** The divider after a field row hops with the row, so its bounds lie below the row's texts. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorFieldDividerFollowsItsRow() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        showHost(reports)
        openTrackRows()
        /** The editor state whose first field row the band crosses. */
        val state = TemplateEditorState.initial(emptyList())
        /** The field row whose divider this case follows. */
        val field = state.fields.first()
        /** Position of that field row among the editor's field entries. */
        val fieldIndex: Int = state.fields.indexOf(field)
        /** The value text the row shows under its label. */
        val valueText: String = field.value.ifEmpty { TEMPLATE_FIELD_NO_VALUE_TEXT }
        /** The band over the row's label, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = fieldRowTextBounds(text = field.label))
        assertTrue("control: the band cuts the field row's text", boxesIn(band = cut).isNotEmpty())
        handOver(reports = reports, band = cut)
        /** Bounds of the row's label after the hop. */
        val label: Rect = fieldRowTextBounds(text = field.label)
        /** Bounds of the row's value line after the hop. */
        val value: Rect = fieldRowTextBounds(text = valueText)
        /** Bounds of the row's insert call after the hop, which its test tag finds because the row speaks it. */
        val insert: Rect = composeTestRule
            .onAllNodesWithTag("insert-text", useUnmergedTree = true)[fieldIndex]
            .fetchSemanticsNode().boundsInRoot
        /** Lowest edge of the row's texts after the hop. */
        val textsBottom: Float = maxOf(label.bottom, value.bottom, insert.bottom)
        /** Bounds of the field row whose bottom edge carries its divider. */
        val rowBox: Rect = taggedBoundsAt(tag = "field-row", index = fieldIndex)
        assertTrue(
            "the row of ${field.label} ends at ${rowBox.bottom}, below its texts ending at $textsBottom",
            rowBox.bottom >= textsBottom - 1f,
        )
    }

    /** The divider after a preview row hops with the row, so its bounds lie below the row's texts. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateEditorPreviewDividerFollowsItsRow() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        showHost(reports)
        openTrackRows()
        /** The editor state whose first preview row the band crosses. */
        val state = TemplateEditorState.initial(emptyList())
        /** The preview row whose divider this case follows. */
        val row = state.previewRows.first()
        /** Position of that preview row among the editor's preview rows. */
        val rowIndex: Int = state.previewRows.indexOf(row)
        /** Bounds of the preview row's title, which is the topmost node with that text. */
        val titleBounds: Rect = topmostTextBounds(row.title)
        /** The band over the row's title, widened to the floor. */
        val cut: TabletopBand = dodgedBandOver(text = titleBounds)
        assertTrue("control: the band cuts the preview row's text", boxesIn(band = cut).isNotEmpty())
        handOver(reports = reports, band = cut)
        /** Bounds of the row's title after the hop. */
        val title: Rect = topmostTextBounds(row.title)
        /** Bounds of the row's supporting line after the hop. */
        val supporting: Rect = topmostTextBounds(row.supporting)
        /** Lowest edge of the row's texts after the hop. */
        val textsBottom: Float = maxOf(title.bottom, supporting.bottom)
        /** Bounds of the preview row whose bottom edge carries its divider. */
        val rowBox: Rect = taggedBoundsAt(tag = "preview-fold", index = rowIndex)
        assertTrue(
            "the row of ${row.title} ends at ${rowBox.bottom}, below its texts ending at $textsBottom",
            rowBox.bottom >= textsBottom - 1f,
        )
    }
}
