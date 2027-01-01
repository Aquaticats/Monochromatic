// Temporary capture of the Memory for track levels setting before and after the generated page replaces the
// hand-written row. It writes PNG pictures into the folder named by MUSIC_PLAYER_MEMORY_SHOTS and is removed again
// before the change lands.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_MEMORY_SHOTS"

/** Device memory used by the captures. */
private const val CAPTURE_DEVICE_MEMORY_MB: Int = 2048

/** Chosen limit used by the chosen captures. */
private const val CAPTURE_CHOSEN_MB: Int = 128

/** Title of the setting, as a listener sees it. */
private const val SETTING_TITLE: String = "Memory for track levels"

/** Draws the memory setting in the named states through the real app host. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class MemoryShotsTest {
    /** Hosts each rendered screen. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds the chosen limit. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts each capture from an automatic limit and an idle sweep. */
    @Before
    fun resetState() {
        TrackLevelMemoryLimitProcess.resetForTests()
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Automatic)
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

    /** Shows the real host in the named appearance, scale, direction and limit and opens the memory setting. */
    private fun show(
        dark: Boolean,
        textScale: Float,
        rtl: Boolean,
        chosenMb: Int?,
    ) {
        TrackLevelMemoryLimitProcess.resetForTests()
        SessionStore.saveTrackLevelMemoryLimit(
            context,
            chosenMb?.let { value -> TrackLevelMemoryLimit.Chosen(megabytes = value) }
                ?: TrackLevelMemoryLimit.Automatic,
        )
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
        val linkRows = composeTestRule.onAllNodes(hasText(SETTING_TITLE) and hasClickAction())
            .fetchSemanticsNodes()
        if (linkRows.isNotEmpty()) {
            composeTestRule.onAllNodes(hasText(SETTING_TITLE) and hasClickAction())[0]
                .performScrollTo().performClick()
            composeTestRule.waitForIdle()
        } else {
            composeTestRule.onNodeWithText(SETTING_TITLE, useUnmergedTree = true)
                .performScrollTo()
            composeTestRule.waitForIdle()
        }
    }

    /** Draws one named picture with the settings selected by the case. */
    private fun picture(
        name: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
        chosenMb: Int? = null,
    ) {
        show(dark = dark, textScale = textScale, rtl = rtl, chosenMb = chosenMb)
        capture(name)
    }

    @Test
    fun narrowLight100Automatic() = picture("narrow-light-100-automatic")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun narrowDark100Automatic() = picture("narrow-dark-100-automatic", dark = true)

    @Test
    fun narrowLight200Automatic() = picture("narrow-light-200-automatic", textScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun narrowDark200Automatic() = picture("narrow-dark-200-automatic", dark = true, textScale = 2f)

    @Test
    fun narrowRtlLight100Automatic() = picture("narrow-rtl-light-100-automatic", rtl = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideLight100Automatic() = picture("wide-light-100-automatic")

    @Test
    @Config(qualifiers = "w851dp-h700dp-night-xxhdpi")
    fun wideDark100Automatic() = picture("wide-dark-100-automatic", dark = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideLight200Automatic() = picture("wide-light-200-automatic", textScale = 2f)

    @Test
    fun narrowLight100Chosen() = picture("narrow-light-100-chosen", chosenMb = CAPTURE_CHOSEN_MB)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wideLight100Chosen() = picture("wide-light-100-chosen", chosenMb = CAPTURE_CHOSEN_MB)
}
