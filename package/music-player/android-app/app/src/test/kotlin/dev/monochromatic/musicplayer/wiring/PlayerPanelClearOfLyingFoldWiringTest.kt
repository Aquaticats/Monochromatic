// Wiring case of the generated player panel on a half-folded phone, rendered for real under Robolectric with the
// generated whole window off and on: no drawn row of the panel lies across the lying fold's band, and the panel ends
// inside the screen.

// What:     `package ...wiring` places this Robolectric Compose test beside the other player-panel wiring cases.
// Why:      The cases share the host fixtures and the accessibility-tree helpers of this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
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
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Width in dp of the half-folded phone the case draws; the report's screen width. */
private const val WINDOW_WIDTH_DP: Int = 411

/** Height in dp of the half-folded phone the case draws; the report's screen height. */
private const val WINDOW_HEIGHT_DP: Int = 891

/** Top edge in dp of the reported lying fold, from the report's half-folded phone. */
private const val FOLD_TOP_DP: Float = 683.33f

/** Bottom edge in dp of the reported lying fold, from the report's half-folded phone. */
private const val FOLD_BOTTOM_DP: Float = 720f

/** Slack in dp between the fold band and the drawn rows, since the two render paths round the band to whole pixels. */
private const val FOLD_SLACK_DP: Float = 1f

/** Slack in dp when comparing a drawn panel edge with the screen edge. */
private const val EDGE_SLACK_DP: Float = 0.5f

/** Days of invented tracks the case opens, enough for a list and a playing song without a long setup. */
private const val TRACK_COUNT: Int = 4

/** Root test tags the two render paths give the drawn player panel. */
private val PANEL_TAGS: List<String> = listOf(TRANSPORT_DECK_TAG, "deck", "side-deck", "card-deck")

/** Content tags of the panel's drawn rows: heading content, seek row and transport-and-mode controls. */
private val ROW_TAGS: List<String> = listOf("heading", "seek-row", "controls")

/** Renders the real player host with a lying fold across the generated panel. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class PlayerPanelClearOfLyingFoldWiringTest {
    /** Compose rule hosting the real host in an activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose saved settings the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Window layout reports this case sends to the host's fold detector. */
    private val foldReports = MutableStateFlow(WindowLayoutInfo(emptyList()))

    /** Puts the process's saved settings into the shape the host expects. */
    @Before
    fun resetProcessState() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = foldReports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = foldReports
            }
        })
    }

    /** Closes the controller's search host and restores the platform tracker. */
    @After
    fun finish() {
        controller.searchHost?.close()
        controller.searchHost = null
        WindowInfoTracker.reset()
    }

    /** Shows the real player host at the half-folded phone's size. */
    private fun showPlayer() {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = WINDOW_WIDTH_DP.dp, height = WINDOW_HEIGHT_DP.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(1_000)
        composeTestRule.waitForIdle()
    }

    /** Taps the first invented song so the panel shows a real playing track. */
    private fun playFirstSong() {
        composeTestRule.onAllNodes(
            hasText(titleOf(0)) or hasContentDescription(titleOf(0), substring = true),
            useUnmergedTree = true,
        )[0].performClick()
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(1_000)
        composeTestRule.waitForIdle()
    }

    /** Reports a lying fold half-opened across the panel at the reported phone's fold. */
    private fun reportLyingFold() {
        /** Pixels per logical pixel of this window. */
        val density: Float = composeTestRule.density.density
        /** Top edge of the reported fold in physical pixels. */
        val foldTopPx: Int = (FOLD_TOP_DP * density).toInt()
        /** Bottom edge of the reported fold in physical pixels. */
        val foldBottomPx: Int = (FOLD_BOTTOM_DP * density).toInt()
        /** The horizontal separating fold the platform reports across the panel. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        foldReports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(1_000)
        composeTestRule.waitForIdle()
    }

    /** Top and bottom of the widened fold band in dp, rounded as the shared Fold global rounds it. */
    private fun foldBandDp(): Pair<Float, Float> {
        /** Pixels per logical pixel of this window. */
        val density: Float = composeTestRule.density.density
        /** Middle of the reported fold in dp. */
        val centreDp: Float = (FOLD_TOP_DP + FOLD_BOTTOM_DP) / 2f
        /** Physical crease floor in dp, the least total clearance the app widens a band to. */
        val floorDp: Float = CREASE_FLOOR_WIDTH_PX / density
        /** Reported fold height in dp. */
        val foldHeightDp: Float = FOLD_BOTTOM_DP - FOLD_TOP_DP
        /** Half of the taller of the floor and the reported band. */
        val halfDp: Float = maxOf(floorDp, foldHeightDp) / 2f
        return floor(centreDp - halfDp) to ceil(centreDp + halfDp)
    }

    /** Returns the placed nodes carrying [tag] in both render paths, ignoring hidden duplicates. */
    private fun placedNodes(tag: String): List<SemanticsNode> =
        composeTestRule.onAllNodes(hasTestTag(tag), useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced }

    /** No drawn row of the panel lies across the lying fold's band, and the panel ends inside the screen. */
    @Test(timeout = CASE_LIMIT_MS)
    fun noPanelRowLiesAcrossALyingFoldAndThePanelEndsInsideTheScreen() {
        controller.openLibrary(alpha(count = TRACK_COUNT))
        showPlayer()
        playFirstSong()
        reportLyingFold()
        /** Top and bottom of the widened fold band in dp. */
        val (bandTopDp, bandBottomDp) = foldBandDp()
        /** Drawn rows of the panel that the layout actually placed. */
        val rows: List<Pair<String, SemanticsNode>> = ROW_TAGS.flatMap { tag ->
            placedNodes(tag).map { node -> tag to node }
        }
        assertTrue("the panel draws its rows, found ${rows.map { it.first }}", rows.isNotEmpty())
        for ((tag, node) in rows) {
            /** Unclipped bounds of the row in dp, converted from root pixels. */
            val bounds = composeTestRule.runOnIdle {
                with(composeTestRule.density) {
                    val rect = node.boundsInRoot
                    listOf(rect.left / density, rect.top / density, rect.right / density, rect.bottom / density)
                }
            }
            /** Top edge of the row in dp. */
            val top = bounds[1]
            /** Bottom edge of the row in dp. */
            val bottom = bounds[3]
            assertTrue(
                "$tag at $top..$bottom lies on the fold band $bandTopDp..$bandBottomDp",
                bottom <= bandTopDp + FOLD_SLACK_DP || top >= bandBottomDp - FOLD_SLACK_DP,
            )
        }
        /** Placed panel roots of the render path under test. */
        val panels: List<SemanticsNode> = PANEL_TAGS.flatMap { tag -> placedNodes(tag) }
        assertTrue("the panel is placed, found ${PANEL_TAGS}", panels.isNotEmpty())
        /** Unclipped bounds of the screen in dp. */
        val screen = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        for (panel in panels) {
            /** Unclipped bounds of the panel in dp. */
            val bounds = composeTestRule.runOnIdle {
                with(composeTestRule.density) {
                    val rect = panel.boundsInRoot
                    listOf(rect.left / density, rect.top / density, rect.right / density, rect.bottom / density)
                }
            }
            /** Top edge of the panel in dp. */
            val top = bounds[1]
            /** Bottom edge of the panel in dp. */
            val bottom = bounds[3]
            assertTrue(
                "the panel at $top..$bottom ends outside the screen's ${screen.bottom.value}",
                bottom <= screen.bottom.value + EDGE_SLACK_DP && top >= -EDGE_SLACK_DP,
            )
        }
    }
}
