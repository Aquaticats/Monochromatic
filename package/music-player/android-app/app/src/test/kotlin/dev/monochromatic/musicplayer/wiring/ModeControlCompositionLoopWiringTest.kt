// Probe: count how often the mode control composes while the player is empty and loading, at the folded
// outer-display widths and text scales.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.modeControlComposeCount
import dev.monochromatic.musicplayer.modeControlSegmentComposeCount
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

private const val PROBE_WINDOW: String = "w600dp-h1100dp-xhdpi"
private const val PROBE_DENSITY: Float = 2.4375f
private const val PROBE_HEIGHT_DP: Int = 994
private const val OUTER_WIDTH_DP: Float = 1080f / PROBE_DENSITY
private val WIDTHS_DP: List<Float> = ((320..480 step 4).map { it.toFloat() } + OUTER_WIDTH_DP).distinct()
private val FONT_SCALES: List<Float> = listOf(1f, 1.25f, 1.5f, 1.75f, 2f)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PROBE_WINDOW)
class ModeControlCompositionLoopWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())
    private var widthDp by mutableStateOf(OUTER_WIDTH_DP)
    private var fontScale by mutableStateOf(1f)
    private var libraryName by mutableStateOf("Music")
    private var folderOpen by mutableStateOf(true)

    @Before
    fun setUp() {
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    private fun frames(count: Int) {
        repeat(count) {
            composeTestRule.mainClock.advanceTimeByFrame()
            composeTestRule.waitForIdle()
        }
    }

    private fun checkAt(label: String, width: Float, font: Float) {
        composeTestRule.runOnIdle {
            fontScale = font
            widthDp = width
            modeControlComposeCount = 0
            modeControlSegmentComposeCount = 0
        }
        composeTestRule.mainClock.advanceTimeBy(1_000L)
        composeTestRule.waitForIdle()
        frames(20)
        val count = modeControlComposeCount
        val segments = modeControlSegmentComposeCount
        println("PROBE $label width=$width font=$font body=$count segments=$segments")
        if (count > 10 || segments > 200) {
            assertTrue(
                "$label: mode control composed $count times and segments $segments times at width=$width font=$font",
                false,
            )
        }
    }

    private fun checkGrid(label: String) {
        for (font in FONT_SCALES) {
            for (width in WIDTHS_DP) {
                checkAt(label, width, font)
            }
        }
    }

    @Test(timeout = CASE_LIMIT_MS * 3)
    fun modeControlComesToRestWhileEmptyAndReading() {
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnIdle {
            controller.openLibrary(
                (1..3).map { number ->
                    Track(uri = "content://media/$number", displayPath = "Music/Track $number.mp3")
                },
            )
        }
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalDensity provides Density(PROBE_DENSITY, fontScale),
            ) {
                playerTheme {
                    Box(modifier = Modifier.size(widthDp.dp, PROBE_HEIGHT_DP.dp)) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                            firstRunMessage = null,
                            libraryName = libraryName,
                            folderOpen = folderOpen,
                        )
                    }
                }
            }
        }
        frames(5)
        checkAt("tracks", OUTER_WIDTH_DP, 1f)
        composeTestRule.runOnIdle {
            controller.closeLibrary()
            controller.beginLoad()
        }
        frames(5)
        checkAt("empty-loading", OUTER_WIDTH_DP, 1f)
        checkGrid("empty-loading")
        composeTestRule.runOnIdle {
            controller.openLibrary(
                (1..3).map { number ->
                    Track(uri = "content://invented/$number", displayPath = "Music/Track $number.mp3")
                },
            )
        }
        frames(5)
        checkAt("loaded", OUTER_WIDTH_DP, 1f)
        composeTestRule.runOnIdle { controller.beginLoad() }
        frames(5)
        checkAt("loaded-loading", OUTER_WIDTH_DP, 1f)
        composeTestRule.runOnIdle { controller.closeLibrary() }
        frames(5)
        checkAt("closed", OUTER_WIDTH_DP, 1f)
        composeTestRule.runOnIdle { controller.beginLoad() }
        frames(5)
        checkAt("closed-loading", OUTER_WIDTH_DP, 1f)
    }
}
