// Temporary probe, deleted before the branch lands: it measures the Settings list's rows and where the last row
// ends at the bottom of the scroll range, in both layouts at three text sizes. Each case fails on purpose with the
// measurements in its message so the numbers reach the log.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Temporary probe class; every case fails with its measurements in the message. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SettingsLastRowProbeTest {
    /** Compose test rule that hosts each case in an empty activity. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Engine that reports playing changes the way the real one does. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], so no native library or audio device is involved. */
    private val controller = PlayerController(engine)

    /** Application context whose preference file holds the settings. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case with a fresh install's settings and an idle sweep. */
    @Before
    fun resetProcessState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SweepProgress.reset()
    }

    /** Shows the real host at [fontScale] and opens Settings. */
    private fun showSettingsAt(fontScale: Float) {
        val scale: State<Float> = mutableStateOf(fontScale)
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, scale.value),
                LocalLayoutDirection provides LayoutDirection.Ltr,
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        readLicenseNotices = { _ -> "" },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
        composeTestRule.waitForIdle()
    }

    /** One clickable row as drawn before any scroll: its spoken name and its bounds in dp. */
    private fun clickableRows(): List<String> {
        val density = composeTestRule.density.density
        val nodes = composeTestRule.onAllNodes(hasClickAction()).fetchSemanticsNodes()
        return nodes.map { node ->
            val label = node.config.getOrNull(SemanticsProperties.ContentDescription)?.firstOrNull() ?: "?"
            val b = node.boundsInRoot
            "%.40s top=%.1f h=%.1f left=%.1f w=%.1f".format(label.replace("\n", " "), b.top / density, b.height / density, b.left / density, b.width / density)
        }.sortedBy { it.substringAfter("top=").substringBefore(" ").toFloatOrNull() ?: 0f }
    }

    /** Measures the list at [fontScale], scrolls it to the very bottom and fails with the numbers. */
    private fun probe(fontScale: Float, layout: String) {
        showSettingsAt(fontScale)
        val density = composeTestRule.density.density
        val lines = StringBuilder()
        lines.append("PROBE layout=").append(layout).append(" scale=").append(fontScale).append(" density=").append(density).append("\n")
        val listNode = composeTestRule.onNode(hasContentDescription("Settings")).fetchSemanticsNode()
        val view = listNode.boundsInRoot
        lines.append("VIEW top=%.1f h=%.1f left=%.1f w=%.1f\n".format(view.top / density, view.height / density, view.left / density, view.width / density))
        clickableRows().forEach { lines.append("BEFORE ").append(it).append("\n") }
        val scrollables = composeTestRule.onAllNodes(hasScrollAction()).fetchSemanticsNodes()
        scrollables.forEach { node ->
            val b = node.boundsInRoot
            val range = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
            lines.append("SCROLLABLE top=%.1f h=%.1f left=%.1f w=%.1f rangeMax=%s value=%s\n".format(b.top / density, b.height / density, b.left / density, b.width / density, range?.maxValue?.invoke()?.div(density), range?.value?.invoke()?.div(density)))
        }
        val target = scrollables.maxByOrNull { it.boundsInRoot.height } 
        if (target != null) {
            val index = scrollables.indexOf(target)
            composeTestRule.onAllNodes(hasScrollAction())[index]
                .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, 1000000f) }
        }
        composeTestRule.waitForIdle()
        clickableRows().forEach { lines.append("AFTER ").append(it).append("\n") }
        val focusAfter = composeTestRule.onNode(hasContentDescription("Settings")).fetchSemanticsNode().boundsInRoot
        lines.append("FOCUSAFTER top=%.1f h=%.1f\n".format(focusAfter.top / density, focusAfter.height / density))
        assertTrue(lines.toString(), false)
    }
    @Test(timeout = CASE_LIMIT_MS)
    fun probeNarrow100() { probe(1f, "narrow") }

    @Test(timeout = CASE_LIMIT_MS)
    fun probeNarrow130() { probe(1.3f, "narrow") }

    @Test(timeout = CASE_LIMIT_MS)
    fun probeNarrow200() { probe(2f, "narrow") }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun probeWide100() { probe(1f, "wide") }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun probeWide130() { probe(1.3f, "wide") }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun probeWide200() { probe(2f, "wide") }
}
