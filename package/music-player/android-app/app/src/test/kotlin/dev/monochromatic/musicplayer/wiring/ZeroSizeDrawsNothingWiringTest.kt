// The seek bar at the start of a song and the volume slider at 100 percent draw no track colour beyond the part of
// their bar that is coloured: a width of 0 px paints nothing, while an unassigned width still fills its parent.
package dev.monochromatic.musicplayer.wiring

// What: `android.content.Context` is the application context whose preferences hold the saved volume.
// Why: each case starts from a known 100 percent volume in the real session store.
//
// In TS you'd write (pseudocode):
// ```ts
// // Context from the Android application.
// ```
import android.content.Context
// What: `toPixelMap` reads the captured Compose picture by pixel coordinates.
// Why: the test judges the colours a listener sees, not layout values behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// // toPixelMap from Compose ui graphics.
// ```
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
// What: `SemanticsProperties` reads the slider's spoken state while a song stands at its start.
// Why: waiting for the real spoken time proves the host reached the start of the song before sampling pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // SemanticsProperties from Compose ui semantics.
// ```
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
// What: `createComposeRule` hosts the real player host; the finders locate the two sliders.
// Why: the cases draw the generated screens the app really shows.
//
// In TS you'd write (pseudocode):
// ```ts
// // Compose test rule, finders and capture from Compose ui test.
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
// What: `ApplicationProvider` gives the application context.
// Why: the volume preference lives in the application's preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// // ApplicationProvider from androidx.test.core.
// ```
import androidx.test.core.app.ApplicationProvider
// What: the player's real host, controller, engine and session store.
// Why: the cases drive the real app host rather than a stand-in screen.
//
// In TS you'd write (pseudocode):
// ```ts
// // imports from the player app package.
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.generated.Theme
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
// What: JUnit and Robolectric run the wiring case on the host JVM with native graphics.
// Why: the drawn pixels come from Robolectric's native renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit and Robolectric imports.
// ```
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
// What: `abs` measures the channel difference from the wanted colour.
// Why: a small tolerance absorbs antialiasing while still catching a track fill drawn where none belongs.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { abs } from 'kotlin.math';
// ```
import kotlin.math.abs

// What: `LENGTH_SEC` is the invented song's length in seconds.
// Why: the slider speaks the song's total time, such as 0:00 of 4:05.
private const val LENGTH_SEC: Double = 245.0

// What: `SONG_START_SPEECH` is the slider's spoken time at the start of the invented song.
// Why: sampling starts only after the host shows the song at 0:00.
private const val SONG_START_SPEECH: String = "0:00 of 4:05"

// What: `SEEK_GAP_SAMPLE_DP` is the middle of the gap between the handle and the unfilled track, in dp.
// Why: at 0:00 the 4 dp handle ends and the unfilled track starts 6 dp later, so this place belongs to the deck.
private const val SEEK_GAP_SAMPLE_DP: Float = 7f

// What: `BEYOND_SLIDER_SAMPLE_DP` is the place past the volume slider's right edge, in dp.
// Why: the slider keeps 16 dp from the row's end edge, so 6 dp past its end is still inside the row.
private const val BEYOND_SLIDER_SAMPLE_DP: Float = 6f

// What: `PIXEL_TOLERANCE` is the total channel difference allowed from the wanted colour.
// Why: an antialiased edge stays near the wanted colour while a wrong track fill is far from it.
private const val PIXEL_TOLERANCE: Int = 12

// What: `assertPixelNear` checks one captured pixel against a wanted colour.
// Why: a failure names the drawn colour and place so a wrong fill is easy to recognise.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertPixelNear(pixel: number, expected: number, name: string): void { ... }
// ```
private fun assertPixelNear(pixel: Int, expected: Int, name: String) {
    // The total difference over the three colour channels.
    val difference = abs(android.graphics.Color.red(pixel) - android.graphics.Color.red(expected)) +
        abs(android.graphics.Color.green(pixel) - android.graphics.Color.green(expected)) +
        abs(android.graphics.Color.blue(pixel) - android.graphics.Color.blue(expected))
    // A difference over the tolerance means another colour was drawn there.
    assertTrue(
        "$name: pixel was #${Integer.toHexString(pixel)}, wanted #${Integer.toHexString(expected)}",
        difference <= PIXEL_TOLERANCE,
    )
}

// What: `ZeroSizeDrawsNothingWiringTest` checks the seek bar at the start of a song and the volume at 100 percent.
// Why: a listener must not see the filled colour in the seek bar's gap or the unfilled colour past the volume slider.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class ZeroSizeDrawsNothingWiringTest {
    // What: `composeTestRule` hosts the real player host in an empty Compose activity.
    // Why: the test captures the drawn window from the real renderer.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: the fake audio engine the controller reports from.
    // Why: the test sets the invented song's length and playhead through it.
    private val engine = ReportingAudioEngine()

    // What: the real player controller over the fake engine.
    // Why: the host reads the controller's song, playhead and settings state.
    private val controller = PlayerController(engine)

    // What: `context` is the application context whose preference store remembers the app volume.
    // Why: every case starts from 100 percent volume as a listener has it by default.
    private val context: Context = ApplicationProvider.getApplicationContext()

    // What: `resetVolume` stores 100 percent volume before each case.
    // Why: another case or an earlier run may have left another persisted percentage.
    @Before
    fun resetVolume() {
        SessionStore.saveAppVolumePercent(context, percent = 100)
    }

    // What: `sliderSpeech` reads the seek bar's spoken time now.
    // Why: waiting for "0:00 of 4:05" proves the song stands at its start before the pixels are read.
    private fun sliderSpeech(): String? = composeTestRule
        .onAllNodesWithContentDescription("Track position", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .firstOrNull { node -> node.layoutInfo.isPlaced }
        ?.config?.getOrNull(SemanticsProperties.StateDescription)

    // What: `seekBarAtTheStartDrawsNothingInItsGap` samples the seek bar's gap at the start of a song.
    // Why: the filled part has width 0 px there and must not paint the gap beside the handle with the accent colour.
    @Test(timeout = CASE_LIMIT_MS)
    fun theSeekBarAtTheStartOfASongDrawsNothingInItsGap() {
        // Draw the real player host with the invented song paused at its start.
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = null,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(Track(uri = "content://media/one", displayPath = "Alpha/Only.mp3")))
            controller.playIndex(0)
            engine.durationSecValue = LENGTH_SEC
            engine.positionSecValue = 0.0
            engine.pause()
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { sliderSpeech() == SONG_START_SPEECH }
        // The bar's own box, from the stop TalkBack rests on.
        val slider = composeTestRule
            .onNodeWithContentDescription("Track position", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        // The drawn picture of the whole window.
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        // The gap between the 4 dp handle and the unfilled track belongs to the deck.
        val gapX = slider.left + SEEK_GAP_SAMPLE_DP * PIXELS_PER_DP
        val gapY = slider.center.y
        assertPixelNear(
            pixels[gapX.toInt(), gapY.toInt()].toArgb(),
            Theme.deck.value.toArgb(),
            "the seek bar draws no filled colour in its gap at the start of a song",
        )
    }

    // What: `theVolumeSliderAtOneHundredDrawsNothingPastItsEnd` samples past the volume slider's right edge.
    // Why: the unfilled part has width 0 px at 100 percent and must not paint the row past the slider.
    @Test(timeout = CASE_LIMIT_MS)
    fun theVolumeSliderAtOneHundredDrawsNothingPastItsEnd() {
        // Draw the real player host over the default 100 percent volume.
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = null,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        composeTestRule.waitForIdle()
        // Open Settings from the top bar, where the Volume slider stands.
        composeTestRule.openSettings()
        // The volume slider's own box, named Volume for TalkBack.
        val slider = composeTestRule.onNodeWithContentDescription("Volume").fetchSemanticsNode().boundsInRoot
        // The drawn picture of the whole window.
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        // A place inside the row's end padding, past the slider's right edge, belongs to the page canvas.
        val pastX = slider.right + BEYOND_SLIDER_SAMPLE_DP * PIXELS_PER_DP
        val pastY = slider.center.y
        assertPixelNear(
            pixels[pastX.toInt(), pastY.toInt()].toArgb(),
            Theme.canvas.value.toArgb(),
            "the volume slider draws no unfilled colour past its right end at 100 percent",
        )
    }
}
