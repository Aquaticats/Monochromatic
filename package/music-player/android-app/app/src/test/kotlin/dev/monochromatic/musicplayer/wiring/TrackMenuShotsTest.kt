// Temporary pictures of the track menu before and after the generated screen replaces the hand-written popup.
// Skipped unless MUSIC_PLAYER_TRACK_MENU_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import android.view.ViewConfiguration
import androidx.compose.ui.test.down
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.up
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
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
    val composeTestRule = createComposeRule()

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
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        /** Row node the finger rests on. */
        val row = composeTestRule.onNode(
            hasContentDescription(titleOf(3), substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        )
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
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
}
