// Temporary timing of opening the Memory for track levels control: the old hand-written row and the generated page
// both run this file, and the caller alternates the two commits on one rented machine. Removed before the change
// lands.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.Density
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TrackLevelMemoryLimitProcess
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Device memory used by the timing cases. */
private const val BENCHMARK_DEVICE_MEMORY_MB: Int = 2048

/** Title of the memory setting and page. */
private const val BENCHMARK_TITLE: String = "Memory for track levels"

/** Test tag of the old hand-written number target. */
private const val BENCHMARK_OLD_NUMBER_TAG: String = "track-level-memory-number"

/** Test tag of the generated page's number target. */
private const val BENCHMARK_NEW_NUMBER_TAG: String = "number-stop"

/** Timed openings of each arm. */
private const val BENCHMARK_ROUNDS: Int = 8

/** Times opening the memory controls of the old hand-written row and the generated page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class MemoryOpeningBenchmarkTest {
    /** Hosts the content in an activity whose lifecycle the cases move. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds the setting. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Whether the host subtree is mounted. */
    private var mounted by mutableStateOf(false)

    /** Mount generation, bumped for every measurement so the host subtree is built from scratch. */
    private var generation by mutableStateOf(0)

    /** Starts each case from an Automatic limit and an idle sweep. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Automatic)
        SweepProgress.reset()
    }

    /** Restores platform state after each case. */
    @After
    fun clearState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit()
            .remove("track_level_memory_limit").commit()
    }

    /** Mounts the real host subtree when [mounted] is true. */
    private fun mountHost() {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, 1f)) {
                playerTheme {
                    if (mounted) {
                        key(generation) {
                            playerHost(
                                controller = controller,
                                feedback = FeedbackHostState(),
                                onChooseFolder = { },
                                deviceMemoryMb = BENCHMARK_DEVICE_MEMORY_MB,
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Times opening Settings and then the memory controls, clicking the Memory row when it is a link. */
    private fun measureOpeningOnce(): Long {
        composeTestRule.runOnIdle { mounted = false }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            generation += 1
            mounted = true
        }
        composeTestRule.waitUntil(timeoutMillis = 60_000) {
            composeTestRule.onAllNodes(hasContentDescription("Settings")).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        val started: Long = System.nanoTime()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitUntil(timeoutMillis = 60_000) {
            composeTestRule.onAllNodes(hasText(BENCHMARK_TITLE)).fetchSemanticsNodes().isNotEmpty()
        }
        val linkRows = composeTestRule.onAllNodes(hasText(BENCHMARK_TITLE) and hasClickAction())
            .fetchSemanticsNodes()
        if (linkRows.isNotEmpty()) {
            composeTestRule.onAllNodes(hasText(BENCHMARK_TITLE) and hasClickAction())[0]
                .performScrollTo().performClick()
        } else {
            composeTestRule.onAllNodes(hasText(BENCHMARK_TITLE))[0].performScrollTo()
        }
        composeTestRule.waitUntil(timeoutMillis = 60_000) {
            composeTestRule.onAllNodes(
                hasTestTag(BENCHMARK_OLD_NUMBER_TAG) or hasTestTag(BENCHMARK_NEW_NUMBER_TAG),
            ).fetchSemanticsNodes().any { node -> node.boundsInRoot.width > 0f && node.boundsInRoot.height > 0f }
        }
        return (System.nanoTime() - started) / 1_000_000
    }

    /** Runs the timed opens in turns and prints their samples, median and range. */
    @Test
    fun openingTime() {
        mountHost()
        measureOpeningOnce()
        val times: MutableList<Long> = mutableListOf()
        repeat(BENCHMARK_ROUNDS) {
            times += measureOpeningOnce()
        }
        val sorted: List<Long> = times.sorted()
        val middle: Int = sorted.size / 2
        val median: Double = if (sorted.size % 2 == 0) {
            (sorted[middle - 1] + sorted[middle]) / 2.0
        } else {
            sorted[middle].toDouble()
        }
        val line: String =
            "MEMORY-OPENING timesMs=$times medianMs=$median rangeMs=${times.min()}..${times.max()}"
        val out: String? = System.getenv("MUSIC_PLAYER_MEMORY_OPENING")
        if (out != null) {
            File(out).writeText(line + "\n")
        }
        println(line)
    }
}
