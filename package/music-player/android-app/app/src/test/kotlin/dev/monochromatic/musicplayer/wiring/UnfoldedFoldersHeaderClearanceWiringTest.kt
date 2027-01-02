// Wiring case of the unfolded left pane header: the Open action ends at the larger of the ordinary bar end padding
// and the pane's end clearance, as every other left-pane text row does.

// What:     `package ...wiring` groups the Robolectric Compose cases, which share the fixtures of this package.
// Why:      The case renders the generated window unfolded beside a reported upright fold.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.graphics.Rect` types the display feature's bounds in physical pixels.
// Why:      The platform window tracker reports a vertical fold across the middle of the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "android/graphics";
// ```
import android.graphics.Rect as AndroidRect

// What:     `import android.content.Context` reaches the saved settings and display metrics.
// Why:      The library is opened through the real controller and the fold's centre comes from the window width.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.compose.foundation.layout.Box` gives the host the whole window.
// Why:      The unfolded header reads the pane width its parent gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.ui.Modifier` gives the enclosing box its fill modifier.
// Why:      The box must span the whole window width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.test.*` finds the Open action and reads its placed bounds.
// Why:      The case compares the button's right edge with the pane width less its end clearance.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, hasClickAction, hasContentDescription, hasTestTag } from "compose/ui/test";
// ```
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.window.layout.*` reports the fold to the window.
// Why:      The header's end clearance follows the shared Fold rule from the reported upright fold.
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

// What:     The app's real host, controller and store put a library in the generated window.
// Why:      The case reads the production header's placed bounds rather than a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as player from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `import kotlinx.coroutines.flow` supplies the one layout report the tracker emits.
// Why:      The generator reads the fold from a cold flow of window layout reports.
//
// In TS you'd write (pseudocode):
// ```ts
// import { flowOf } from "kotlinx/coroutines/flow";
// ```
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf

// What:     `import org.junit.*` supplies the lifecycle, equality assertion and test runner.
// Why:      One case renders the real window once and reads its bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of the 851 dp wide unfolded inner display at 390 dpi, matching the fold's inner panel. */
private const val WINDOW_QUALIFIER: String = "w851dp-h891dp-390dpi"

/** Slack in dp for an edge rounded to a whole pixel. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Title of the invented library shown in the left pane header. */
private const val HEADER_TITLE: String = "Aster Vale"

// What:     `class UnfoldedFoldersHeaderClearanceWiringTest` holds the left pane header's end-clearance case.
// Why:      The clearance comes from the reported fold, so only the real composed window shows whether its header reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("unfolded folders header clearance", () => { /* rendered case */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = WINDOW_QUALIFIER)
class UnfoldedFoldersHeaderClearanceWiringTest {
    /** Compose rule that hosts the case's window in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context that holds the saved settings and display metrics. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine whose library the window shows. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the window expects. */
    @Before
    fun resetProcessState() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Puts the real platform window tracker back after the case supplied its own fold. */
    @After
    fun restoreWindowTracker() {
        WindowInfoTracker.reset()
    }

    /** Reports an upright fold line across the middle of the window. */
    private fun reportFoldLine() {
        /** Window metrics of this test's qualifiers. */
        val metrics = context.resources.displayMetrics
        /** Middle column of the window in physical pixels. */
        val centrePx: Int = metrics.widthPixels / 2
        /** The upright fold line across the window's middle. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(centrePx, 0, centrePx, metrics.heightPixels)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** The one layout report the fake tracker emits. */
        val layout = WindowLayoutInfo(listOf(fold))
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = flowOf(layout)
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = flowOf(layout)
            }
        })
    }

    /** On the left pane of a creased inner display the Open action ends before the crease clearance. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theOpenActionEndsBeforeThePaneEndClearance() {
        reportFoldLine()
        controller.openLibrary(
            listOf(
                Track(
                    uri = "content://invented/tree/clearance/document/0",
                    displayPath = "$HEADER_TITLE/${titleOf(0)}.mp3",
                ),
            ),
        )
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.fillMaxSize()) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        libraryName = HEADER_TITLE,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Pixels per dp of this window, which the fold and clearance are expressed in. */
        val density: Float = composeTestRule.density.density
        /** Clearance of the left pane beside an upright fold that reports no width. */
        val clearance = leftPaneClearance(creaseWidthPx = 0f, density = density)
        /** Bounds in root pixels of the placed left pane header. */
        val headerBounds = composeTestRule.onAllNodes(hasTestTag("unfolded-folders-header"), useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }.boundsInRoot
        /** Right edge of the left pane in dp. */
        val paneRightDp: Float = headerBounds.right / density
        /** Bounds of the placed Open action, the header's trailing control. */
        val openBounds = composeTestRule
            .onAllNodes(hasClickAction() and hasContentDescription("Open folder"), useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }.boundsInRoot
        /** Right edge of the Open action in dp. */
        val openRightDp: Float = openBounds.right / density
        /** Right edge the pane end clearance leaves for the header's trailing control. */
        val expectedRight: Float = paneRightDp - clearance.endDp
        assertEquals(
            "Open action right edge with pane end clearance ${clearance.endDp} dp",
            expectedRight,
            openRightDp,
            EDGE_SLACK_DP,
        )
    }
}
