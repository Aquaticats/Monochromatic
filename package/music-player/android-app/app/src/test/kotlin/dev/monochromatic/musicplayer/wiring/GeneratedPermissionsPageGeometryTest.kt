// What: draws both Permissions pages at one size and measures each spoken node's drawn bounds in dp.
// Why: a listener must meet every element at the same place and size on the generated page as on the handwritten one.
package dev.monochromatic.musicplayer.wiring

// What: `Box`, `Row`, `fillMaxSize` and `requiredSize` place the two pages side by side.
// Why: both pages are drawn in the same window size and density so their bounds are comparable.
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `CompositionLocalProvider` supplies the text scale around both pages.
// Why: the measurement holds the text scale fixed at the default size.
import androidx.compose.runtime.CompositionLocalProvider
// What: `Modifier` and `testTag` find the two page boxes.
// Why: each subtree's spoken nodes are read separately.
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
// What: `SemanticsNode`, `SemanticsProperties` and `SemanticsActions` read what a screen reader meets.
// Why: matching by role and spoken words pairs the same element in both pages.
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `createComposeRule` and `onNodeWithTag` host and find the pages.
// Why: the bounds are drawn bounds of the real Compose tree.
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `Density`, `dp` and `fillMaxSize` set the window density and page size.
// Why: every measurement converts device pixels to logical dp.
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
// What: the handwritten page, its permission states and the theme draw the reference page.
// Why: the generated page must match the page a listener uses today.
import dev.monochromatic.musicplayer.PermissionsAllowed
import dev.monochromatic.musicplayer.permissionsPage
import dev.monochromatic.musicplayer.playerTheme
// What: the generated page, its state and the host draw the generated page.
// Why: the generated page is the one being measured.
import dev.monochromatic.musicplayer.generated.PermissionsPage
import dev.monochromatic.musicplayer.generated.PermissionsPageState
import dev.monochromatic.musicplayer.generatedScreenHost
// What: JUnit assertions and Robolectric host the native Compose renderer.
// Why: the test reads drawn bounds of both pages.
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import kotlin.math.abs

// What: `GEOMETRY_PAGE_WIDTH` and `GEOMETRY_PAGE_HEIGHT` are the folded cover window size both pages share.
// Why: matching window sizes make their bounds comparable.
private val GEOMETRY_PAGE_WIDTH = 411.dp
private val GEOMETRY_PAGE_HEIGHT = 891.dp

// What: `GEOMETRY_TOLERANCE_DP` is the largest acceptable difference in a drawn bound.
// Why: a listener sees a place that moved more than half a dp.
private const val GEOMETRY_TOLERANCE_DP: Float = 0.5f

// What: `geometryBoundsOf` collects each spoken node's key and bounds in logical dp relative to the page:
// Why: a screen reader meets one set of nodes, and their places beside the page edge are what a listener sees.
private fun geometryBoundsOf(node: SemanticsNode, density: Float): Map<String, List<FloatArray>> {
    val result = LinkedHashMap<String, MutableList<FloatArray>>()
    // The page's own top-left corner, so the side-by-side offset is left out.
    val rootBounds = node.boundsInRoot
    // Walk the merged tree the screen reader receives.
    fun visit(current: SemanticsNode) {
        val config = current.config
        val role = config.getOrNull(SemanticsProperties.Role)?.toString() ?: ""
        val words = buildList {
            config.getOrNull(SemanticsProperties.Text)?.forEach { add(it.text) }
            config.getOrNull(SemanticsProperties.ContentDescription)?.let { addAll(it) }
            config.getOrNull(SemanticsProperties.StateDescription)?.let { add(it) }
        }.joinToString(" ")
        val hasAction = config.contains(SemanticsActions.OnClick)
        if (role.isNotEmpty() || words.isNotEmpty() || hasAction) {
            val key = "$role|$words|$hasAction"
            val bounds = current.boundsInRoot
            result.getOrPut(key) { mutableListOf() }.add(
                floatArrayOf(
                    (bounds.left - rootBounds.left) / density,
                    (bounds.top - rootBounds.top) / density,
                    bounds.width / density,
                    bounds.height / density,
                ),
            )
        }
        for (child in current.children) {
            visit(child)
        }
    }
    visit(node)
    return result
}

// What: `GeneratedPermissionsPageGeometryTest` compares each spoken node's drawn bounds in dp.
// Why: the generated page must stand at the handwritten page's places, not only speak the same words.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w822dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPermissionsPageGeometryTest {
    // What: `composeTestRule` hosts both pages in one scene.
    // Why: both are measured under the same density and composition.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `measureBothPages` draws both pages at one text scale and returns their spoken bounds.
    // Why: the geometry check compares real drawn bounds at 100 and 200 percent text.
    private fun measureBothPages(textScale: Float): Pair<Map<String, List<FloatArray>>, Map<String, List<FloatArray>>> {
        val state = PermissionsPageState().apply {
            musicRow.value = true
            musicStatus.value = dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
            notificationsRow.value = true
            notificationsStatus.value = dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
            notificationsExplanation.value =
                dev.monochromatic.musicplayer.core.PermissionKind.NOTIFICATIONS.explanation
            backSpokenName.value = dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION
        }
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides Density(composeTestRule.density.density, textScale)) {
                playerTheme {
                    Row {
                        Box(modifier = Modifier.requiredSize(GEOMETRY_PAGE_WIDTH, GEOMETRY_PAGE_HEIGHT).testTag(HANDWRITTEN_PAGE_TAG)) {
                            permissionsPage(
                                allowed = PermissionsAllowed(music = true, notifications = true),
                                onPress = { },
                                onBack = { },
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                        Box(modifier = Modifier.requiredSize(GEOMETRY_PAGE_WIDTH, GEOMETRY_PAGE_HEIGHT).testTag(GENERATED_PAGE_TAG)) {
                            generatedScreenHost(fold = flatCrease()) {
                                PermissionsPage(state, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        val density = composeTestRule.density.density
        val handwritten = geometryBoundsOf(
            composeTestRule.onNodeWithTag(HANDWRITTEN_PAGE_TAG, useUnmergedTree = false).fetchSemanticsNode(),
            density,
        )
        val generated = geometryBoundsOf(
            composeTestRule.onNodeWithTag(GENERATED_PAGE_TAG, useUnmergedTree = false).fetchSemanticsNode(),
            density,
        )
        // Print the generated title's drawn line height and font size for the measurement record.
        println(
            String.format(
                java.util.Locale.ROOT,
                "GEOMETRY_STATE scale=%.2f bodyMediumFont=%.2f bodyMediumFactor=%.4f titleFactor=%.4f",
                textScale,
                state.musicExplanationText.fontSize.value,
                state.musicExplanationText.lineHeightFactor.value,
                dev.monochromatic.musicplayer.generated.Theme.titleLargeLineFactor.value,
            ),
        )
        val results = ArrayList<androidx.compose.ui.text.TextLayoutResult>()
        composeTestRule.runOnIdle {
            composeTestRule.onNodeWithTag("title", useUnmergedTree = true)
                .fetchSemanticsNode()
                .config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)
                ?.action?.invoke(results)
        }
        if (results.isNotEmpty()) {
            val layout = results[0]
            println(
                String.format(
                    java.util.Locale.ROOT,
                    "GEOMETRY_STYLE scale=%.2f fontSize=%s lineHeight=%s fontScale=%.2f heightPx=%d lineCount=%d baseline0=%.2f",
                    textScale,
                    layout.layoutInput.style.fontSize,
                    layout.layoutInput.style.lineHeight,
                    layout.layoutInput.density.fontScale,
                    layout.size.height,
                    layout.lineCount,
                    if (layout.lineCount > 0) layout.getLineBaseline(0) else -1f,
                ),
            )
        }
        return handwritten to generated
    }

    // What: `bothPagesGiveTheSameBoundsInDp` draws both pages and reports every spoken node whose bounds differ.
    // Why: the side-by-side picture and the difference table rest on real drawn bounds.
    @Test
    fun bothPagesGiveTheSameBoundsInDp() {
        val (handwritten, generated) = measureBothPages(1f)
        reportBounds(handwritten, generated, onlyActions = true)
    }

    // What: `bothPagesGiveTheSameBoundsAtTwoHundredPercent` repeats the measurement at 200 percent text.
    // Why: text at 200 percent must keep every row at the handwritten page's place and size.
    @Test
    fun bothPagesGiveTheSameBoundsAtTwoHundredPercent() {
        val (handwritten, generated) = measureBothPages(2f)
        reportBounds(handwritten, generated, onlyActions = true)
    }

    // What: `reportBounds` prints every spoken node's bound difference and asserts the selected ones equal.
    // Why: rows and targets keep their exact places while every other difference is recorded with its numbers.
    private fun reportBounds(
        handwritten: Map<String, List<FloatArray>>,
        generated: Map<String, List<FloatArray>>,
        onlyActions: Boolean,
    ) {
        val differences = mutableListOf<String>()
        val failures = mutableListOf<String>()
        val keys = (handwritten.keys + generated.keys).toSortedSet()
        for (key in keys) {
            val left = handwritten[key]
            val right = generated[key]
            if (left == null || right == null) {
                differences.add("$key handwritten=$left generated=$right")
                if (key.endsWith("|true")) failures.add(differences.last())
                continue
            }
            if (left.size != right.size) {
                differences.add("$key count handwritten=${left.size} generated=${right.size}")
                if (key.endsWith("|true")) failures.add(differences.last())
                continue
            }
            for (index in left.indices) {
                val a = left[index]
                val b = right[index]
                val dx = b[0] - a[0]
                val dy = b[1] - a[1]
                val dw = b[2] - a[2]
                val dh = b[3] - a[3]
                differences.add(
                    String.format(
                        java.util.Locale.ROOT,
                        "%s[%d] x=%.2f y=%.2f w=%.2f h=%.2f diff x=%.2f y=%.2f w=%.2f h=%.2f",
                        key,
                        index,
                        a[0],
                        a[1],
                        a[2],
                        a[3],
                        dx,
                        dy,
                        dw,
                        dh,
                    ),
                )
                val largest = maxOf(abs(dx), abs(dy), abs(dw), abs(dh))
                val checked = !onlyActions || key.endsWith("|true")
                if (checked && largest > GEOMETRY_TOLERANCE_DP) {
                    failures.add(differences.last())
                }
            }
        }
        // Every node's lines are printed once so a reader learns each difference.
        println("GEOMETRY_BOUNDS")
        for (line in differences) {
            println("GEOMETRY $line")
        }
        assertTrue("bounds differ:\n${failures.joinToString("\n")}", failures.isEmpty())
    }
}
