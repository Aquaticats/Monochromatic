// Wiring cases of the template editor's field rows (D58, D110, D120, D130), rendered for real under Robolectric in the
// generated window: the text of a field row starts in the column of the section headings, with and without the crease
// inset of the right pane, and the ring that lies inside the row's edge keeps its gap to that text.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host and read the drawn template editor.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android's `Rect` types the bounds of the vertical folding feature the platform reports.
// Why:      The crease cases hand the host a real vertical fold across the middle of the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "android/graphics";
// ```
import android.graphics.Rect as AndroidRect

// What:     Android's context gives saved templates and the window metrics the fold is placed in.
// Why:      The host reads the stored template and the test places a fold across the window's centre.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     Compose's runtime and density locals supply the direction and text scale under test.
// Why:      The cases loop both directions, both text sizes and both crease states in the real window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, mutableStateOf } from "compose/runtime";
// import { LocalDensity, LocalLayoutDirection } from "compose/ui/platform";
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.LayoutDirection

// What:     `androidx.window.layout` reports the folding features the host reads.
// Why:      The crease cases send a real vertical FoldingFeature through the platform tracker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FoldingFeature, WindowInfoTracker, WindowInfoTrackerDecorator, WindowLayoutInfo } from "@androidx/window/layout";
// ```
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.roundToInt
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Qualifier of a 400 dp wide pane at one physical pixel per dp, so a pixel is a dp. */
private const val EDITOR_QUALIFIER = "w400dp-h800dp-mdpi"

/** Qualifier of the unfolded 850 dp wide window at the inner display's density. */
private const val WIDE_QUALIFIER: String = "w850dp-h800dp-390dpi"

/** Width of the unfolded window in dp. */
private const val WIDE_WINDOW_WIDTH_DP: Float = 850f

/** Width in physical pixels of the reported vertical fold. */
private const val FOLD_WIDTH_PX: Int = 12

/** Slack in dp for two sizes that must be equal; layout rounds each edge to a pixel. */
private const val COLUMN_SLACK_DP: Float = 0.6f

/** Depth in dp of the two focus rings inside the row's edge. */
private const val EDITOR_RING_DEPTH_DP: Float = 3f

/** Least gap in dp from the ring's inner edge to the text (D120). */
private const val EDITOR_RING_TEXT_GAP_DP: Float = 8f

/** A reported vertical fold and the pane columns it makes in the window. */
private class VerticalFold(
    /** The folding feature handed to the host. */
    val fold: FoldingFeature,
    /** Left edge in dp of the right Settings pane. */
    val paneLeftDp: Float,
    /** Start edge in dp of the editor's text inside the pane. */
    val textInsetDp: Float,
)

// What:     `class TemplateEditorAlignmentWiringTest` groups the cases of the field rows' text column.
// Why:      A row that pads its content for the ring puts the text right of the headings; the cases read the bounds
//           of the real editor to pin the column.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("template editor alignment", () => { /* cases rendered in the real host */ });
// ```
/** Renders the template editor in the real host and compares the field rows with the section headings. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = EDITOR_QUALIFIER)
class TemplateEditorAlignmentWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose stored templates and window metrics the test reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Editor state on the default track rows template, previewing the invented stand-in tracks. */
    private val state: TemplateEditorState = TemplateEditorState.initial(emptyList())

    /** Reading direction of the editor, changed by the direction case. */
    private val editorDirection = mutableStateOf(LayoutDirection.Ltr)

    /** System text scale of the editor, changed by the text-size case. */
    private val editorFontScale = mutableStateOf(1f)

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

    /** Makes the host's crease detector read [reports] from the platform tracker. */
    private fun trackFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** Returns the vertical fold across this window's centre and the pane columns it gives. */
    private fun verticalFold(): VerticalFold {
        /** Window metrics of this test's qualifiers. */
        val metrics = context.resources.displayMetrics
        /** Physical pixels per dp. */
        val density = metrics.density
        /** Middle column of the window in pixels. */
        val centrePx = metrics.widthPixels / 2
        /** Left edge of the reported fold in pixels. */
        val leftPx = centrePx - FOLD_WIDTH_PX / 2
        /** Right edge of the reported fold in pixels. */
        val rightPx = leftPx + FOLD_WIDTH_PX
        /** The vertical fold the platform reports across the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(leftPx, 0, rightPx, metrics.heightPixels)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** Left edge in dp of the right Settings pane, at the fold's centre as the Fold global rounds it. */
        val paneLeftDp = ((leftPx + rightPx) / 2f / density).roundToInt().toFloat()
        /** Half of the physical crease clearance in dp, which the editor text keeps from the pane edge. */
        val halfClearanceDp = maxOf(CREASE_FLOOR_WIDTH_PX, (rightPx - leftPx).toFloat()) / 2f / density
        return VerticalFold(
            fold = fold,
            paneLeftDp = paneLeftDp,
            textInsetDp = maxOf(16f, halfClearanceDp),
        )
    }

    /** Shows the real host in the wide window over [reports] and opens Settings. */
    private fun showWide(reports: MutableStateFlow<WindowLayoutInfo>) {
        trackFolds(reports)
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, editorFontScale.value),
                LocalLayoutDirection provides editorDirection.value,
            ) {
                playerTheme {
                    playerHost(
                        controller = PlayerController(ReportingAudioEngine()),
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
        composeTestRule.waitForIdle()
    }

    /** Shows the real host in the narrow cover window, opens Settings and opens the Track rows editor. */
    private fun showCover(direction: LayoutDirection = LayoutDirection.Ltr) {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides direction) {
                playerTheme {
                    playerHost(
                        controller = PlayerController(ReportingAudioEngine()),
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
        composeTestRule.onNode(
            hasContentDescription("Track rows", substring = true) and hasClickAction(),
            useUnmergedTree = true,
        ).performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** Bounds of the text node of the first field row's label, read from the unmerged tree. */
    private fun firstFieldLabelBounds(): DpRect = composeTestRule
        .onAllNodes(
            hasText(state.fields.first().label).and(hasAnyAncestor(hasTestTag("field-row"))),
            useUnmergedTree = true,
        )[0].getUnclippedBoundsInRoot()

    /** Bounds of the first field row, which is the row that holds the first field's label. */
    private fun firstFieldRowBounds(): DpRect = composeTestRule
        .onAllNodes(hasTestTag("field-row"), useUnmergedTree = true)[0]
        .getUnclippedBoundsInRoot()

    /** Bounds in dp of the heading above the field rows. */
    private fun fieldsHeadingBounds(): DpRect = composeTestRule
        .onNode(hasText("Fields"), useUnmergedTree = true)
        .getUnclippedBoundsInRoot()

    /** Bounds in dp of the page title. */
    private fun titleBounds(): DpRect = composeTestRule
        .onNode(
            hasText(state.kind.label) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
            useUnmergedTree = true,
        )
        .getUnclippedBoundsInRoot()

    /** In the embedded editor the title, the Fields heading and the field text share one start edge in every direction. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun titleAndFieldTextShareTheStartEdgeAtBothTextSizesAndDirections() {
        /** The fold handed to the host for the crease arms. */
        val crease = verticalFold()
        /** Window layout reports the case changes between no fold and the upright fold. */
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(crease.fold)))
        showWide(reports)
        for (direction in listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)) {
            for (scale in listOf(1f, 2f)) {
                for (withFold in listOf(false, true)) {
                    editorDirection.value = direction
                    editorFontScale.value = scale
                    reports.value = if (withFold) {
                        WindowLayoutInfo(listOf(crease.fold))
                    } else {
                        WindowLayoutInfo(emptyList())
                    }
                    composeTestRule.waitForIdle()
                    /** Start edge in dp of the page title. */
                    val titleStart = startEdge(titleBounds(), direction)
                    for ((name, bounds) in listOf(
                        "Fields heading" to fieldsHeadingBounds(),
                        "field text" to firstFieldLabelBounds(),
                    )) {
                        assertEquals(
                            "$name at $direction, $scale scale, fold=$withFold",
                            titleStart,
                            startEdge(bounds, direction),
                            COLUMN_SLACK_DP,
                        )
                    }
                }
            }
        }
    }

    // What:     `fieldTextSitsUnderTheHeadingOnTheCover` checks the editor without a crease inset.
    // Why:      The ring used to reserve 3 dp of padding inside the row, which put the field text at 19 dp while the
    //           headings stayed at 16 dp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("field text under the heading", () => { expect(label.left).toBe(heading.left); });
    // ```
    /** With no inset the field's label starts at the heading's x. */
    @Test(timeout = CASE_LIMIT_MS)
    fun fieldTextSitsUnderTheHeadingOnTheCover() {
        showCover()
        /** Bounds of the section heading above the rows. */
        val heading: DpRect = fieldsHeadingBounds()
        assertEquals("heading column", 16f, heading.left.value, COLUMN_SLACK_DP)
        assertEquals("field text column", heading.left.value, firstFieldLabelBounds().left.value, COLUMN_SLACK_DP)
    }

    // What:     `fieldTextSitsUnderTheHeadingBesideTheCrease` checks the editor with the crease inset.
    // Why:      The crease inset moves the whole editor column, so the label and the heading must move together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("field text under the heading beside the crease", () => { expect(label.left).toBe(heading.left); });
    // ```
    /** With the crease inset of the inner display the label starts at the heading's x. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun fieldTextSitsUnderTheHeadingBesideTheCrease() {
        /** The vertical fold across the window's centre. */
        val crease = verticalFold()
        showWide(MutableStateFlow(WindowLayoutInfo(listOf(crease.fold))))
        /** Bounds of the section heading above the rows. */
        val heading: DpRect = fieldsHeadingBounds()
        assertEquals(
            "heading column",
            crease.paneLeftDp + crease.textInsetDp,
            heading.left.value,
            COLUMN_SLACK_DP,
        )
        assertEquals("field text column", heading.left.value, firstFieldLabelBounds().left.value, COLUMN_SLACK_DP)
    }

    // What:     `fieldTextKeepsItsGapToTheRingInsideTheRow` checks the room between the ring and the text.
    // Why:      The ring lies inside the row's edge (D120) and the text must keep 8 dp from its inner edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("gap to the ring", () => { expect(label.left - row.left - 3).toBeGreaterThanOrEqual(8); });
    // ```
    /** The label starts at least 8 dp past the 3 dp ring from the row's edge. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun fieldTextKeepsItsGapToTheRingInsideTheRow() {
        /** The vertical fold across the window's centre. */
        val crease = verticalFold()
        showWide(MutableStateFlow(WindowLayoutInfo(listOf(crease.fold))))
        /** Distance from the ring's inner edge to the start of the label. */
        val gap: Float = firstFieldLabelBounds().left.value - firstFieldRowBounds().left.value - EDITOR_RING_DEPTH_DP
        assertTrue("gap from ring to text is $gap dp", gap >= EDITOR_RING_TEXT_GAP_DP)
    }

    // What:     `fieldRowBoxReachesThePaneEdgeBesideTheCrease` checks the box of a field row with the crease inset.
    // Why:      The crease moves text only (D130): the row's box, its state layer and its inside ring keep the pane's
    //           edges, so the row spans the pane while its label starts at the heading's x.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("field row box spans the pane", () => { expect(row.left).toBe(0); expect(row.right).toBe(paneWidth); });
    // ```
    /** With the crease inset the first field row still reaches both pane edges. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun fieldRowBoxReachesThePaneEdgeBesideTheCrease() {
        /** The vertical fold across the window's centre. */
        val crease = verticalFold()
        showWide(MutableStateFlow(WindowLayoutInfo(listOf(crease.fold))))
        /** Bounds of the first field row's box. */
        val box: DpRect = firstFieldRowBounds()
        assertEquals("row box start", crease.paneLeftDp, box.left.value, COLUMN_SLACK_DP)
        assertEquals("row box end", WIDE_WINDOW_WIDTH_DP, box.right.value, COLUMN_SLACK_DP)
    }

    // What:     `previewTextSitsUnderTheHeadingBesideTheCrease` checks the preview rows after the inset moved.
    // Why:      The inset used to pad the whole scrolling column and is now added to each text, so every text must
    //           still start in the heading column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("preview under the heading", () => { expect(previewTitle.left).toBe(previewHeading.left); });
    // ```
    /** The first preview row's title starts at the x of the `Preview` heading. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun previewTextSitsUnderTheHeadingBesideTheCrease() {
        /** The vertical fold across the window's centre. */
        val crease = verticalFold()
        showWide(MutableStateFlow(WindowLayoutInfo(listOf(crease.fold))))
        /** Bounds of the `Preview` heading. */
        val heading: DpRect = composeTestRule.onAllNodes(hasText("Preview"), useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        /** Bounds of the first preview row's title, the topmost node with that text. */
        val title: DpRect = composeTestRule
            .onAllNodes(hasText(state.previewRows.first().title), useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        assertEquals(
            "heading column",
            crease.paneLeftDp + crease.textInsetDp,
            heading.left.value,
            COLUMN_SLACK_DP,
        )
        assertEquals("preview title column", heading.left.value, title.left.value, COLUMN_SLACK_DP)
    }

    /** The template field's floating label stands at the reading start edge in right-to-left. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFieldLabelStandsAtTheStartEdgeInRightToLeft() {
        showCover(direction = LayoutDirection.Rtl)
        /** Bounds of the outline box of the template field. */
        val box = composeTestRule.onAllNodes(hasSetTextAction(), useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        /** Bounds of the floating label on the outline, found by its element tag because its role is none. */
        val label = composeTestRule.onAllNodesWithTag("template-label", useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        assertTrue(
            "the label ends at ${label.right.value} near the field's right edge ${box.right.value}",
            label.right.value >= box.right.value - 24f,
        )
        assertTrue(
            "the label starts at ${label.left.value} past the field centre",
            label.left.value > (box.left.value + box.right.value) / 2f,
        )
    }

    /** The scrollbar is the thin touch bar while the last input is touch. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theScrollbarIsTheThinTouchBar() {
        showCover()
        /** Bounds of the scrollbar thumb track. */
        val bar = composeTestRule.onNode(hasContentDescription("Scroll position"), useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertEquals("scrollbar width", 4f, bar.right.value - bar.left.value, COLUMN_SLACK_DP)
    }
}
