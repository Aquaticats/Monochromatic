// A picture of the two-pane track list at 2560 by 1600 pixels and 130 percent text, beside the one a tablet shows.
// Skipped unless MUSIC_PLAYER_ROW_SHOTS names the folder the picture goes to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.measureFormatPeakDbtp
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Number of invented songs in the shot library. */
private const val SHOT_SONG_COUNT: Int = 100

/** Library index of the playing song, the eighth, which the list opens on. */
private const val SHOT_PLAYING: Int = 7

/** Seconds of every invented song's measure, so every row shows the same length line as the tablet's. */
private const val SHOT_DURATION_SEC: Double = 90.0

/** True peak of every invented song's measure in dBTP, so every row shows the same peak line. */
private const val SHOT_PEAK_DBTP: Double = -77.7

/** Supporting line of every invented song, computed from the shot duration and peak as the template prints it. */
private val SHOT_LINE: String =
    "${SHOT_DURATION_SEC.toInt() / 60}:${(SHOT_DURATION_SEC.toInt() % 60).toString().padStart(2, '0')} " +
        measureFormatPeakDbtp(SHOT_PEAK_DBTP)

/** Invented adjectives that name the shot library's songs. */
private val SHOT_ADJECTIVES: List<String> = listOf(
    "Amber", "Birch", "Copper", "Dune", "Ember", "Fjord", "Glass", "Harbour", "Iris", "Juniper",
)

/** Invented nouns that name the shot library's songs. */
private val SHOT_NOUNS: List<String> = listOf(
    "Meadow", "Lantern", "Northbound", "Paper Boats", "Quiet Street", "River", "Snowfall", "Morning",
)

/** Renders the two-pane list at the tablet's pixels and text scale and writes its PNG when asked. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1280dp-h800dp-night-xhdpi")
class RowShotsTest {
    /** Compose test rule that hosts the player host in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Engine that records loads without a native library or audio device. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine] that holds the invented library. */
    private val controller = PlayerController(engine)

    /** Saves the default track-rows template and resets the sweep state before the shot. */
    @Before
    fun resetProcessState() {
        /** Application context the host reads the saved templates through. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, TemplateKind.TRACK_ROWS.defaultTemplate)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** One invented track of the shot library, numbered from zero. */
    private fun shotTrack(number: Int): Track {
        /** Invented adjective of this track's title. */
        val adjective: String = SHOT_ADJECTIVES[number % SHOT_ADJECTIVES.size]
        /** Invented noun of this track's title. */
        val noun: String = SHOT_NOUNS[(number / SHOT_ADJECTIVES.size) % SHOT_NOUNS.size]
        /** Three-digit number that starts the title. */
        val title: String = "${(number + 1).toString().padStart(3, '0')} $adjective $noun"
        return Track(uri = "content://media/invented/$number", displayPath = "Music/Aster Vale/$title.mp3")
    }

    /** Draws the two-pane list at 2560 by 1600 pixels and 130 percent text and saves its picture when asked. */
    @Test
    @Config(qualifiers = "w1280dp-h800dp-night-xhdpi")
    fun twoPaneListAtTabletSizeAndOnePointThreeText() {
        /** Folder the picture goes to, or null when the shot was not asked for. */
        val folderName: String? = System.getenv("MUSIC_PLAYER_ROW_SHOTS")
        assumeTrue(folderName != null)
        controller.openLibrary((0 until SHOT_SONG_COUNT).map { number -> shotTrack(number) })
        controller.playIndex(SHOT_PLAYING)
        composeTestRule.setContent {
            /** Density and text scale of the window. */
            val density = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(density.density, fontScale = 1.3f),
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            controller.mergeMeasures(
                (0 until SHOT_SONG_COUNT).associate { number ->
                    controller.uriAt(number)!! to TrackMeasure(
                        durationSec = SHOT_DURATION_SEC,
                        peakDbtp = SHOT_PEAK_DBTP,
                        peakExact = true,
                    )
                },
            )
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasText(SHOT_LINE), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        /** Folder the picture goes to. */
        val into = File(requireNotNull(folderName)).apply { mkdirs() }
        File(into, "two-pane-list-at-2560x1600.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }
}
