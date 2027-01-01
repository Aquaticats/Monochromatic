// Cases of the unfolded player's left half: its header, folder browser and deck keep the same bounds when Search opens
// in the right half, on an opened phone held upright and sideways with the Fold inner display's crease.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases render the real player host and read the bounds of the nodes it places.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.app.Activity` names the activity the WindowManager layout flow is asked about.
// Why:      The fake tracker answers the Activity overload that the host's crease reader calls through its context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Activity } from "android/app";
// ```
import android.app.Activity

// What:     `import android.graphics.Rect as AndroidRect` imports Android's pixel rectangle under a name of its own.
// Why:      The test also imports Compose's Rect, and the fold report asks for Android's rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect as AndroidRect } from "android/graphics";
// ```
import android.graphics.Rect as AndroidRect

// What:     `import android.content.Context` is the context type of the tracker's other overload.
// Why:      Overriding both overloads keeps the fake complete for the compiler.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context
import android.view.ViewConfiguration

// What:     `import androidx.compose.material3.MaterialTheme` supplies the colors and type the host draws with.
// Why:      The host reads Material roles, so rendering it outside a theme would draw default colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.ui.geometry.Rect` is a node's rectangle in root pixels.
// Why:      The cases compare each left-half node's placed rectangle before and after Search opens.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "compose/ui/geometry";
// ```
import androidx.compose.ui.geometry.Rect

// What:     `import androidx.compose.ui.semantics.SemanticsNode` is one node of the semantics tree.
// Why:      Its bounds and children are walked to collect everything in the left half.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.SemanticsNode

// What:     `import androidx.compose.ui.semantics.SemanticsActions` names the click action key of interactive nodes.
// Why:      The Settings case compares the left pane's clickable rows, whose boxes do not change with label weight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What:     `import androidx.compose.ui.semantics.SemanticsProperties` names the text, description and tag keys.
// Why:      Each collected node is labeled by those properties so a moved node can be told apart in a failure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What:     `import androidx.compose.ui.semantics.getOrNull` reads a semantics key that a node may not carry.
// Why:      Most nodes carry only some of the properties used for a label.
//
// In TS you'd write (pseudocode):
// ```ts
// const getOrNull = (node, key) => node.config[key] ?? null;
// ```
import androidx.compose.ui.semantics.getOrNull

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` gives each case an empty activity.
// Why:      The wiring cases render the real host in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "compose/ui/test/junit4";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithContentDescription` finds the Search button by its spoken name.
// Why:      The case opens Search through the control the user presses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithContentDescription } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onNodeWithContentDescription

// What:     `import androidx.compose.ui.test.onRoot` fetches the root semantics node.
// Why:      The whole window's semantics tree is walked from that node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.test.hasClickAction` selects nodes a press can activate.
// Why:      The Settings rows and the File details menu entry are clickable nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasClickAction } from "compose/ui/test";
// ```
import androidx.compose.ui.test.hasClickAction

// What:     `import androidx.compose.ui.test.hasTestTag` selects the node a test tag names.
// Why:      The folder browser tag finds the underlying page root while a dialog stands over it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasTestTag } from "compose/ui/test";
// ```
import androidx.compose.ui.test.hasTestTag

// What:     `import androidx.compose.ui.test.hasText` selects nodes whose text holds a given string.
// Why:      The Settings rows and dialog title are found by their words.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasText } from "compose/ui/test";
// ```
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText

// What:     `import androidx.compose.ui.test.longClick` performs a long press on a node.
// Why:      A long press on a track row opens its context menu.
//
// In TS you'd write (pseudocode):
// ```ts
// import { longClick } from "compose/ui/test";
// ```

// What:     `import androidx.compose.ui.test.onAllNodesWithText` lists nodes carrying some text.
// Why:      The case waits until the File details dialog has appeared.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onAllNodesWithText } from "compose/ui/test";
// ```

// What:     `import androidx.compose.ui.test.onNodeWithText` finds one node by its text.
// Why:      The Settings row and the File details menu entry are pressed by their labels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithText } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onNodeWithText

// What:     `import androidx.compose.ui.test.performClick` presses the node it is called on.
// Why:      Search, Settings rows and File details open through a press on their controls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performClick } from "compose/ui/test";
// ```
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.test.performTouchInput` sends a touch gesture to a node.
// Why:      A long press opens the track row's menu.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performTouchInput } from "compose/ui/test";
// ```
import androidx.compose.ui.test.performTouchInput

// What:     `import androidx.test.core.app.ApplicationProvider` gives the app context that holds saved settings.
// Why:      The templates and sweep state are process-wide, so each case resets them through a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import androidx.window.layout.FoldingFeature` names the fold orientation, state and occlusion types.
// Why:      The invented fold is flat and vertical, as the Fold's inner display reports it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FoldingFeature } from "androidx/window/layout";
// ```
import androidx.window.layout.FoldingFeature

// What:     `import androidx.window.layout.WindowInfoTracker` is the entry the app asks for window layout reports.
// Why:      Its decorator hook lets the case supply the invented fold that the real host reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInfoTracker } from "androidx/window/layout";
// ```
import androidx.window.layout.WindowInfoTracker

// What:     `import androidx.window.layout.WindowInfoTrackerDecorator` decorates every tracker the app creates.
// Why:      The case replaces the tracker with one that reports the invented fold.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WindowInfoTrackerDecorator } from "androidx/window/layout";
// ```
import androidx.window.layout.WindowInfoTrackerDecorator

// What:     `import androidx.window.layout.WindowLayoutInfo` holds the display features of one layout report.
// Why:      The fake tracker emits one report with the vertical fold.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowLayoutInfo } from "androidx/window/layout";
// ```
import androidx.window.layout.WindowLayoutInfo

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, controller, engine and tags the case uses.
// Why:      The case renders the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, PlayerController, ReportingAudioEngine } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FOLDER_PICKER_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost

// What:     `import kotlinx.coroutines.flow.Flow` is a stream of values that the window tracker returns.
// Why:      The fake tracker's layout report is a one-value flow.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Observable } from "rxjs";
// ```
import kotlinx.coroutines.flow.Flow

// What:     `import kotlinx.coroutines.flow.flowOf` builds a flow that emits its given values once.
// Why:      The fake tracker emits the invented layout once when the host collects it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { of } from "rxjs";
// ```
import kotlinx.coroutines.flow.flowOf

// What:     `import org.junit.*` brings in the assertions, cleanup, setup and test annotations.
// Why:      Each case renders once, opens Search once and compares the two left halves.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, beforeEach, afterEach, test } from "test";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The Fold's inner display upright: 851 dp wide by 883 dp high at 390 dpi. */
private const val UPRIGHT_INNER_DISPLAY: String = "w851dp-h883dp-390dpi"

/** The Fold's inner display held sideways: 883 dp wide by 851 dp high at 390 dpi. */
private const val SIDEWAYS_INNER_DISPLAY: String = "w883dp-h851dp-390dpi"

/** Slack in physical pixels for the split between the two equal halves. */
private const val HALF_SLACK_PX: Float = 1f

/** Template that makes each track row show its file extension. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** Height of the invented fold's vertical bounds in pixels; width zero makes it a vertical line. */
private const val FOLD_HEIGHT_PX: Int = 100

/** Number of invented folders whose names fill the left half's folder browser. */
private const val FOLDER_COUNT: Int = 8

// What:     `private data class LeftHalfNode` holds one left-half node's label and placed rectangle.
// Why:      Comparing the whole sorted list catches a node that moved, vanished or appeared in the left half.
//
// In TS you'd write (pseudocode):
// ```ts
// type LeftHalfNode = { label: string; left: number; top: number; right: number; bottom: number };
// ```
/** One node of the left half as its label and rectangle in root pixels. */
private data class LeftHalfNode(
    /** Text, spoken description and test tag that name the node. */
    val label: String,
    /** Left edge in root pixels. */
    val left: Float,
    /** Top edge in root pixels. */
    val top: Float,
    /** Right edge in root pixels. */
    val right: Float,
    /** Bottom edge in root pixels. */
    val bottom: Float,
)

// What:     `class UnfoldedLeftHalfStaysWiringTest` groups the upright and sideways cases.
// Why:      The left half's bounds are only known from a real laid-out host at a real crease state.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("unfolded left half stays", () => { /* upright and sideways cases */ });
// ```
/** Renders the real host on an opened phone and compares the left half before and after Search opens. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class UnfoldedLeftHalfStaysWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine, so no native library or audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], which owns the library the host draws. */
    private val controller = PlayerController(engine)

    /** Feedback queue the host reads, kept empty in these cases. */
    private val feedback = FeedbackHostState()

    // What:     `@Before fun resetProcessState()` starts each case with known settings and the invented fold.
    // Why:      Robolectric keeps process state across cases, and the host reads the crease from WindowManager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beforeEach(() => { saveTemplate(...); overrideWindowInfoTracker(...); });
    // ```
    /** Resets the settings and installs a fake WindowManager tracker reporting a vertical zero-width fold. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved template and auto-play setting. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        /** The Fold's inner display crease: a vertical line of zero reported width. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, 0, 0, FOLD_HEIGHT_PX)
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
                override fun windowLayoutInfo(activity: Activity): Flow<WindowLayoutInfo> = flowOf(layout)
            }
        })
    }

    // What:     `@After fun restoreWindowInfoTracker()` removes the fake tracker after each case.
    // Why:      The decorator is process-wide, so leaving it installed would affect every later test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // afterEach(() => resetWindowInfoTracker());
    // ```
    /** Restores the real WindowManager tracker after each case. */
    @After
    fun restoreWindowInfoTracker() {
        WindowInfoTracker.reset()
    }

    /** Invented tracks in separate folders, so the left half's header, rail and folder names all have content. */
    private fun folders(): List<Track> = (0 until FOLDER_COUNT).map { index ->
        /** Name of the folder at this position. */
        val folder = "Album " + index.toString().padStart(2, '0')
        Track(uri = "content://invented/folder/$index", displayPath = "$folder/${titleOf(index)}.mp3")
    }

    /** Shows the real host over the controller's library and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Opens Search through the right header's Search button and waits for its frames. */
    private fun openSearch() {
        composeTestRule.onNodeWithContentDescription("Search music").performClick()
        composeTestRule.waitForIdle()
    }

    /** Text, spoken description and test tag that name one node, for failure messages and ordering. */
    private fun labelOf(node: SemanticsNode): String {
        /** Visible text lines of the node, if any. */
        val text: String = node.config.getOrNull(SemanticsProperties.Text)
            ?.joinToString(separator = "|") { item -> item.text }
            .orEmpty()
        /** Spoken descriptions of the node, without the selection marker its Selected state carries. */
        val description: String = node.config.getOrNull(SemanticsProperties.ContentDescription)
            ?.map { item ->
                when {
                    item == "Current page" -> ""
                    item.startsWith("Current page. ") -> item.removePrefix("Current page. ")
                    else -> item
                }
            }
            ?.filter { item -> item.isNotEmpty() }
            ?.joinToString(separator = "|")
            .orEmpty()
        /** Test tag of the node, if any. */
        val tag: String = node.config.getOrNull(SemanticsProperties.TestTag).orEmpty()
        return "text=$text;description=$description;tag=$tag"
    }

    /** Root semantics node of the window. */
    private fun windowRoot(): SemanticsNode = composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode()

    /** Every placed semantics node wholly in the left half, sorted so equal layouts compare equal. */
    private fun leftHalfNodes(): List<LeftHalfNode> = leftHalfNodesFrom(root = windowRoot(), controlsOnly = false)

    /** Every placed node wholly in the left half of [root], keeping only clickable controls when [controlsOnly]. */
    private fun leftHalfNodesFrom(root: SemanticsNode, controlsOnly: Boolean): List<LeftHalfNode> {
        /** Half the window width in root pixels, where the two equal panes meet. */
        val halfWidth: Float = root.boundsInRoot.width / 2f
        /** Nodes still to visit, with [root] as the only starting node. */
        val pending = ArrayDeque<SemanticsNode>()
        /** Every visited node. */
        val visited = mutableListOf<SemanticsNode>()
        pending.add(root)
        while (pending.isNotEmpty()) {
            /** Next node to visit. */
            val node: SemanticsNode = pending.removeLast()
            visited.add(node)
            pending.addAll(node.children)
        }
        return visited.mapNotNull { node ->
            if (controlsOnly && !node.config.contains(SemanticsActions.OnClick)) {
                return@mapNotNull null
            }
            /** Placed rectangle of this node in root pixels. */
            val bounds: Rect = node.boundsInRoot
            if (bounds.width <= 0f || bounds.height <= 0f || bounds.right > halfWidth + HALF_SLACK_PX) {
                return@mapNotNull null
            }
            LeftHalfNode(
                label = labelOf(node),
                left = bounds.left,
                top = bounds.top,
                right = bounds.right,
                bottom = bounds.bottom,
            )
        }.sortedWith(
            compareBy<LeftHalfNode> { node -> node.top }
                .thenBy { node -> node.left }
                .thenBy { node -> node.bottom }
                .thenBy { node -> node.right }
                .thenBy { node -> node.label },
        )
    }

    /** Asserts that both left halves hold the same nodes at the same places. */
    private fun assertSameLeftHalf(before: List<LeftHalfNode>, after: List<LeftHalfNode>) {
        assertEquals("left half node count\nbefore=$before\nafter=$after", before.size, after.size)
        before.indices.forEach { index ->
            assertEquals("left half node $index", before[index], after[index])
        }
    }

    /** Opens Search and compares every left-half node with its place before Search opened. */
    private fun assertLeftHalfStaysWhenSearchOpens() {
        controller.openLibrary(folders())
        showHost()
        /** Left-half nodes while Search is closed. */
        val closed: List<LeftHalfNode> = leftHalfNodes()
        openSearch()
        /** Left-half nodes while Search is open in the right half. */
        val open: List<LeftHalfNode> = leftHalfNodes()
        assertSameLeftHalf(closed, open)
    }

    /** Upright, the left half keeps its nodes and places when Search opens in the right half. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UPRIGHT_INNER_DISPLAY)
    fun uprightSearchKeepsTheLeftHalf() {
        assertLeftHalfStaysWhenSearchOpens()
    }

    /** Sideways, the left half keeps its nodes and places when Search opens in the right half. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SIDEWAYS_INNER_DISPLAY)
    fun sidewaysSearchKeepsTheLeftHalf() {
        assertLeftHalfStaysWhenSearchOpens()
    }

    /** The root of the page under a popup or dialog, found from the folder browser node inside it. */
    private fun pageRoot(): SemanticsNode {
        /** The folder browser node of the underlying page. */
        var root: SemanticsNode = composeTestRule
            .onNode(hasTestTag(FOLDER_PICKER_TAG), useUnmergedTree = true)
            .fetchSemanticsNode()
        while (true) {
            /** Parent of the current node, or null once the root is reached. */
            val parent: SemanticsNode = root.parent ?: break
            root = parent
        }
        return root
    }

    /** Whether the clickable Settings row whose spoken label holds [name] reports selected. */
    private fun rowSelected(name: String): Boolean = composeTestRule
        .onNode(hasClickAction() and hasContentDescription(name, substring = true))
        .fetchSemanticsNode().config.getOrNull(SemanticsProperties.Selected) == true

    /** The Settings list stays put while a row opens its editor in the Settings right half. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UPRIGHT_INNER_DISPLAY)
    fun settingsDetailOpeningKeepsTheLeftHalf() {
        controller.openLibrary(folders())
        showHost()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitForIdle()
        assertTrue("Track rows starts as the chosen row", rowSelected("Track rows"))
        assertFalse("Playing track starts unchosen", rowSelected("Playing track"))
        /** Settings left-half rows before another row is chosen. */
        val before: List<LeftHalfNode> = leftHalfNodesFrom(root = windowRoot(), controlsOnly = true)
        composeTestRule.onNode(hasClickAction() and hasContentDescription("Playing track", substring = true)).performClick()
        composeTestRule.waitForIdle()
        /** Settings left-half rows after its right half shows the playing-track editor. */
        val after: List<LeftHalfNode> = leftHalfNodesFrom(root = windowRoot(), controlsOnly = true)
        assertSameLeftHalf(before, after)
        assertFalse("Track rows stops being the chosen row", rowSelected("Track rows"))
        assertTrue("Playing track becomes the chosen row", rowSelected("Playing track"))
    }

    /** The player left half stays put while File details opens in its own window over the screen. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UPRIGHT_INNER_DISPLAY)
    fun fileDetailsOpeningKeepsTheLeftHalf() {
        controller.openLibrary(folders())
        showHost()
        /** Left-half nodes of the player page before its menu opens. */
        val before: List<LeftHalfNode> = leftHalfNodesFrom(root = pageRoot(), controlsOnly = false)
        /** Row node the finger rests on. */
        val row = composeTestRule.onNodeWithText(titleOf(0))
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription("File details", substring = true) and hasClickAction()).performClick()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            // The shared dialog gives its button's words to TalkBack as its description.
            composeTestRule.onAllNodes(hasContentDescription("Close file details")).fetchSemanticsNodes().isNotEmpty()
        }
        /** Left-half nodes of the player page after the File details dialog opened over it. */
        val after: List<LeftHalfNode> = leftHalfNodesFrom(root = pageRoot(), controlsOnly = false)
        assertSameLeftHalf(before, after)
    }
}
