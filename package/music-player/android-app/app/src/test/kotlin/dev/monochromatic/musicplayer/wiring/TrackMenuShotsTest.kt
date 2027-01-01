// Temporary pictures of the track menu before and after the generated screen replaces the hand-written popup.
// Skipped unless MUSIC_PLAYER_TRACK_MENU_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import org.junit.After
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackMenuShotsTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Input mode manager of the host activity, set while its content stands. */
    private lateinit var inputModes: InputModeManager

    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Before
    fun resetProcessState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        RuntimeEnvironment.setFontScale(1f)
    }

    @After
    fun restoreTextScale() {
        RuntimeEnvironment.setFontScale(1f)
    }

    private fun shoot(name: String, fontScale: Float = 1f) {
        val folder: String = System.getenv("MUSIC_PLAYER_TRACK_MENU_SHOTS") ?: return
        assumeTrue(folder.isNotEmpty())
        RuntimeEnvironment.setFontScale(fontScale)
        controller.openLibrary(alpha(6))
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        // The Menu key opens the menu on the focused song row, as a hardware keyboard does (D114); the capture
        // harness opens it this way in both drawings because a long press takes the platform hold time to fire.
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onRoot().performKeyInput {
            keyDown(Key.AltLeft)
            pressKey(Key.Two)
            keyUp(Key.AltLeft)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Menu) }
        composeTestRule.waitForIdle()
        val into = File(folder).apply { mkdirs() }
        val wmgClass = Class.forName("android.view.WindowManagerGlobal")
        val wmg = wmgClass.getMethod("getInstance").invoke(null)
        val viewsField = wmgClass.getDeclaredField("mViews").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val views = viewsField.get(wmg) as List<View>
        val config = context.resources.configuration
        val report = StringBuilder()
        report.append("keyboard=${config.keyboard} hardKeyboardHidden=${config.hardKeyboardHidden} ")
        report.append("fontScale=${config.fontScale} layoutDirection=${config.layoutDirection} ")
        report.append("screenWidthDp=${config.screenWidthDp} screenHeightDp=${config.screenHeightDp}\n")
        views.forEachIndexed { index, view ->
            report.append("view $index ${view.javaClass.name} ${view.width}x${view.height}\n")
            if (view.javaClass.name == "androidx.compose.ui.window.PopupLayout" && view.width > 0 && view.height > 0) {
                val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
                view.draw(Canvas(bitmap))
                File(into, "$name.png").outputStream().use { out ->
                    bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
                }
            }
        }
        File(into, "$name.txt").writeText(report.toString())
    }

    @Test
    @Config(qualifiers = COVER_LIGHT)
    fun light100() = shoot("old-light-100")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100() = shoot("old-dark-100")

    @Test
    @Config(qualifiers = COVER_LIGHT)
    fun light200() = shoot("old-light-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h700dp-mdpi")
    fun narrow100() = shoot("old-narrow-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-mdpi")
    fun wide100() = shoot("old-wide-100")

    @Test
    @Config(qualifiers = "ar-w411dp-h891dp-xxhdpi")
    fun rtl100() = shoot("old-rtl-100")

    @Test
    @Config(qualifiers = "$COVER_LIGHT-qwerty")
    fun keyboardAttached() = shoot("old-keyboard")

    @Test
    @Config(qualifiers = "$COVER_LIGHT-nokeys")
    fun keyboardAbsent() = shoot("old-nokeys")

    @Test
    @Config(qualifiers = "w411dp-h320dp-mdpi")
    fun lowWindow() = shoot("old-low-100")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun darkText200() = shoot("old-dark-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h700dp-mdpi")
    fun narrowText200() = shoot("old-narrow-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "w851dp-h700dp-mdpi")
    fun wideText200() = shoot("old-wide-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "ar-w411dp-h891dp-xxhdpi")
    fun rtlText200() = shoot("old-rtl-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "$COVER_LIGHT-qwerty")
    fun keyboardText200() = shoot("old-keyboard-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h320dp-mdpi")
    fun lowText200() = shoot("old-low-200", fontScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h320dp-night-mdpi")
    fun lowDark() = shoot("old-low-dark-100")
}
