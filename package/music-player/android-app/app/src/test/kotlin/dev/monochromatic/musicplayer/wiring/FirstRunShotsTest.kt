// Draws the first-run pane through the real player host for the before-and-after pictures, and writes each picture
// to the folder named by MUSIC_PLAYER_FIRST_RUN_SHOTS. Skipped when that variable names no folder.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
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

/** Writes pictures of the first-run pane for comparison. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class FirstRunShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())

    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    /** Draws the declined first-run message and writes one picture of the whole window. */
    private fun shoot(
        name: String,
        scale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
    ) {
        val folder: String? = System.getenv("MUSIC_PLAYER_FIRST_RUN_SHOTS")
        assumeTrue(folder != null)
        val into = File(folder!!).apply { mkdirs() }
        val shown = trackListMessage(
            state = FirstRunState.DECLINED,
            folderName = null,
            onAllowAccess = {},
            onOpenFolder = {},
        )
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, scale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = {},
                        firstRunMessage = shown,
                        libraryName = libraryDisplayName(null),
                        folderOpen = false,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        File(into, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    @Test
    fun light100() = shoot("light-100")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100() = shoot("dark-100")

    @Test
    fun light200() = shoot("light-200", scale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xxhdpi")
    fun narrow100() = shoot("narrow-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wide100() = shoot("wide-100")

    @Test
    fun rtl100() = shoot("rtl-100", direction = LayoutDirection.Rtl)
}
