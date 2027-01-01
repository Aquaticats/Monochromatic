// Temporary capture of the Settings page before and after the generated page replaces the hand-written one.
// It writes PNG pictures into the folder named by MUSIC_PLAYER_SETTINGS_SHOTS and is removed before the change lands.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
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
import java.io.File
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_SETTINGS_SHOTS"

/** Device memory used by the captures. */
private const val CAPTURE_DEVICE_MEMORY_MB: Int = 2048

/** Draws Settings in the named states through the real app host. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SettingsShotsTest {
    /** Hosts each rendered screen. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds the settings. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts each capture from the default settings and an idle sweep. */
    @Before
    fun resetState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveAppVolumePercent(context, percent = 100)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveInvertTheme(context, enabled = false)
        SweepProgress.reset()
    }

    /** The folder the run named for pictures, or null when this run asked for none. */
    private fun shotsFolder(): File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { folder ->
        File(folder).apply { mkdirs() }
    }

    /** Writes the root image as a PNG file under the shots folder. */
    private fun capture(name: String) {
        val folder = shotsFolder() ?: return
        File(folder, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Shows the real host in the named appearance, scale and direction and opens Settings. */
    private fun show(dark: Boolean, textScale: Float, rtl: Boolean) {
        composeTestRule.setContent {
            val configuration = Configuration(LocalConfiguration.current).apply {
                uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or
                    if (dark) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
            }
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(inherited.density, textScale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    playerHost(
                        controller = PlayerController(ReportingAudioEngine()),
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        deviceMemoryMb = CAPTURE_DEVICE_MEMORY_MB,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitForIdle()
    }

    /** Draws one named picture with the settings selected by the case. */
    private fun picture(
        name: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
    ) {
        show(dark = dark, textScale = textScale, rtl = rtl)
        capture(name)
    }

    @Test
    fun narrowLight100() = picture("narrow-light-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun narrowDark100() = picture("narrow-dark-100", dark = true)

    @Test
    fun narrowLight200() = picture("narrow-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun narrowDark200() = picture("narrow-dark-200", dark = true, textScale = 2f)

    @Test
    fun narrowRtlLight100() = picture("narrow-rtl-light-100", rtl = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideLight100() = picture("wide-light-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-night-xxhdpi")
    fun wideDark100() = picture("wide-dark-100", dark = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideLight200() = picture("wide-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideRtlLight100() = picture("wide-rtl-light-100", rtl = true)
}
