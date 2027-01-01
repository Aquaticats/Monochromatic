// What: counts how many times the Compose Path support builds its geometry when the path scales, redraws or changes.
// Why: a path must be built once per geometry change, not at every frame and not when it is only scaled.
package screensonce.runtime

// What: `androidx.compose.foundation.background` gives the sibling box a real drawn node.
// Why: changing the sibling's colour recomposes its content and must not rebuild the path.
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` place the path and its unchanged sibling.
// Why: scaling the path changes its constraints without changing its commands.
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` provides the app environment around the test content.
// Why: the support view runs inside Material on the phone.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.Composable` marks the counted wrapper around SlintPath.
// Why: the wrapper counts recompositions of the path call beside the geometry builds.
import androidx.compose.runtime.Composable
// What: `androidx.compose.runtime.Stable` marks the counter holder as stable for Compose skipping.
// Why: passing one stable holder lets the counted path wrapper skip when none of its own inputs changed.
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` and `Color` configure the tested nodes.
// Why: the test changes fill colour and box size through ordinary Compose state.
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `androidx.compose.ui.platform.testTag` names the root so the test waits for the real frame.
// Why: waitForIdle draws each changed state once.
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test.junit4.v2.createComposeRule` runs the real Compose renderer under Robolectric.
// Why: the build count comes from a rendered composable, not a pure function call.
import androidx.compose.ui.test.junit4.v2.createComposeRule
// What: `androidx.compose.ui.test.onNodeWithTag` waits for the rendered root.
// Why: the test needs the initial frame and each changed frame to settle.
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.unit.dp` expresses the logical size of the path box.
// Why: Slint sizes are logical pixels and mdpi dp are equal in this test.
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric annotations run the test on the host JVM with native graphics.
// Why: the count must come from the renderer the app uses.
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PathCounts` holds the composition and geometry build counts one test reads.
// Why: one stable holder keeps the counted wrapper skippable when its own inputs did not change.
@Stable
private class PathCounts {
    // How many times the counted path wrapper composed.
    var compositions: Int = 0
    // How many times the path geometry builder ran.
    var builds: Int = 0
}

// What: `CountedPath` wraps SlintPath with primitive inputs and one stable counter holder.
// Why: Compose skips this wrapper when its inputs and the sibling's update leave them equal.
@Composable
private fun CountedPath(
    width: Float,
    commands: String,
    fill: Color,
    counts: PathCounts,
) {
    counts.compositions += 1
    SlintPath(
        modifier = Modifier.requiredSize(width.dp, 64.dp),
        commands = commands,
        fill = SolidColor(fill),
        viewboxWidth = 24f,
        viewboxHeight = 24f,
        onGeometryBuilt = { counts.builds += 1 },
    )
}

// What: `SlintPathPerformanceTest` counts path geometry builds across frames, scaling, colour changes and new commands.
// Why: a path built at every frame or rebuilt when scaled would cost every screen that animates or resizes it.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPathPerformanceTest {
    // What: `rule` starts the Compose activity that draws the path.
    // Why: the counts come from real Compose frames.
    @get:Rule
    val rule = createComposeRule()

    // What: `scalingRedrawingAndUnchangedSiblingsBuildThePathOnce` changes everything except the commands.
    // Why: scaling, fill changes and sibling updates must leave one built path, while new commands build a second.
    @Test
    fun scalingRedrawingAndUnchangedSiblingsBuildThePathOnce() {
        // The logical width of the path's box, changed to show scaling alone does not rebuild the path.
        val boxWidth = mutableStateOf(64f)
        // The fill colour, changed to show a redraw alone does not rebuild the path.
        val fillColor = mutableStateOf(Color(0xFFCC3366))
        // The sibling's colour, changed to show an unrelated update does not recompose or rebuild the path.
        val siblingColor = mutableStateOf(Color.Red)
        // The path commands, changed once at the end of the test.
        val commands = mutableStateOf("M4 4 L20 4 L20 20 L4 20 Z")
        // The two counters the test reads.
        val counts = PathCounts()
        // How many times the sibling box's content composed.
        var siblingCompositions = 0
        rule.setContent {
            MaterialTheme {
                Box(Modifier.testTag("root")) {
                    CountedPath(
                        width = boxWidth.value,
                        commands = commands.value,
                        fill = fillColor.value,
                        counts = counts,
                    )
                    Box(
                        Modifier
                            .requiredSize(8.dp, 8.dp)
                            .background(siblingColor.value),
                    ) {
                        siblingCompositions += 1
                    }
                }
            }
        }
        rule.waitForIdle()
        // The first draw builds the path once.
        val initialBuilds = counts.builds
        val initialPathCompositions = counts.compositions
        val initialSiblingCompositions = siblingCompositions
        // Advance several frames without a change: nothing rebuilds.
        rule.mainClock.advanceTimeByFrame()
        rule.mainClock.advanceTimeByFrame()
        rule.waitForIdle()
        // Change only the sibling's colour: the path call skips recomposition and keeps its built geometry.
        siblingColor.value = Color.Blue
        rule.waitForIdle()
        val afterSiblingBuilds = counts.builds
        val afterSiblingPathCompositions = counts.compositions
        // Change only the fill colour: the path recomposes and redraws but does not rebuild its geometry.
        fillColor.value = Color(0xFF3366CC)
        rule.waitForIdle()
        // Scale the path box: its geometry is reused and drawn at the new size.
        boxWidth.value = 96f
        rule.waitForIdle()
        val buildsAfterScale = counts.builds
        // Change the commands once: this builds a second path.
        commands.value = "M2 2 L22 2 L22 22 L2 22 Z"
        rule.waitForIdle()
        println(
            "PERF path buildsInitial=$initialBuilds buildsAfterSibling=$afterSiblingBuilds " +
                "buildsAfterScale=$buildsAfterScale finalBuilds=${counts.builds} " +
                "pathCompositionsInitial=$initialPathCompositions " +
                "pathCompositionsAfterSibling=$afterSiblingPathCompositions " +
                "pathCompositionsFinal=${counts.compositions} " +
                "siblingCompositionsInitial=$initialSiblingCompositions " +
                "siblingCompositionsFinal=$siblingCompositions",
        )
        if (initialBuilds != 1) {
            throw AssertionError("the first draw must build the path once, built $initialBuilds")
        }
        if (counts.builds != 2) {
            throw AssertionError("only the commands change may build again; final builds were ${counts.builds}")
        }
        if (afterSiblingPathCompositions != initialPathCompositions) {
            throw AssertionError(
                "the path call must skip when only its sibling changed; " +
                    "went from $initialPathCompositions to $afterSiblingPathCompositions",
            )
        }
        if (counts.compositions != initialPathCompositions + 3) {
            throw AssertionError(
                "the path composes only for its fill, width and commands changes; " +
                    "went from $initialPathCompositions to ${counts.compositions}",
            )
        }
        if (siblingCompositions != initialSiblingCompositions + 1) {
            throw AssertionError(
                "the sibling composes once for its colour change; " +
                    "went from $initialSiblingCompositions to $siblingCompositions",
            )
        }
    }
}
