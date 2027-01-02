// Temporary pictures of the first start, for the old and new drawings side by side.
// Skipped unless MUSIC_PLAYER_FIRST_RUN_CAPTURE_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.trackListMessage
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Writes pictures of the first start at 100 percent text on the 411 dp cover at density two. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
class FirstRunCaptureTest {
    /** Compose rule that hosts the real player host. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a fake engine with no tracks. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Saves the row template the host reads, as the first-start cases do. */
    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    /** Draws the declined first-start message and writes the whole window to `name.png`. */
    private fun shoot(name: String) {
        val folder: String = System.getenv("MUSIC_PLAYER_FIRST_RUN_CAPTURE_SHOTS").orEmpty()
        assumeTrue("MUSIC_PLAYER_FIRST_RUN_CAPTURE_SHOTS is not set", folder.isNotEmpty())
        val into = File(folder).apply { mkdirs() }
        val shown = trackListMessage(
            state = FirstRunState.DECLINED,
            folderName = null,
            onAllowAccess = { },
            onOpenFolder = { },
        )
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = shown,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        composeTestRule.waitForIdle()
        val bitmap = composeTestRule.onRoot().captureToImage().asAndroidBitmap()
        println("CAPTURE $name bitmap=${bitmap.width}x${bitmap.height}")
        File(into, "$name.png").outputStream().use { out ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Light picture at 100 percent text. */
    @Test
    fun light100() = shoot("first-run-light-100")

    /** Dark picture at 100 percent text. */
    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun dark100() = shoot("first-run-dark-100")
}
