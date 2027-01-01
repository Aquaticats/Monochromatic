// Temporary pictures of the track menu before and after the generated screen replaces the hand-written popup.
// Skipped unless MUSIC_PLAYER_TRACK_MENU_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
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
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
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
    }

    private fun shoot(name: String, fontScale: Float = 1f, rtl: Boolean = false) {
        val folder: String = System.getenv("MUSIC_PLAYER_TRACK_MENU_SHOTS") ?: return
        assumeTrue(folder.isNotEmpty())
        controller.openLibrary(alpha(6))
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(
            hasText(titleOf(3)) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        ).performTouchInput { longClick() }
        composeTestRule.waitForIdle()
        val into = File(folder).apply { mkdirs() }
        val popup = composeTestRule.onAllNodes(
            isRoot() and hasAnyDescendant(hasText("Start shuffle from here")),
        )
        File(into, "$name.png").outputStream().use { out ->
            popup[0].captureToImage().asAndroidBitmap().compress(Bitmap.CompressFormat.PNG, 100, out)
        }
        val wmgClass = Class.forName("android.view.WindowManagerGlobal")
        val wmg = wmgClass.getMethod("getInstance").invoke(null)
        val viewsField = wmgClass.getDeclaredField("mViews").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val views = viewsField.get(wmg) as List<View>
        val report = StringBuilder()
        views.forEachIndexed { index, view ->
            report.append("view $index ${view.javaClass.name} ${view.width}x${view.height}\n")
            if (view.width > 0 && view.height > 0) {
                val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
                view.draw(Canvas(bitmap))
                File(into, "$name-view$index.png").outputStream().use { out ->
                    bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
                }
            }
        }
        File(into, "$name-views.txt").writeText(report.toString())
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
    @Config(qualifiers = COVER_LIGHT)
    fun rtl100() = shoot("old-rtl-100", rtl = true)
}
