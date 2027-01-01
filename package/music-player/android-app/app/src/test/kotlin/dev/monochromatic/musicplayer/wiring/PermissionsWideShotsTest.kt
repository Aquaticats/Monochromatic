// Temporary picture test for the wide generated Permissions page, removed after the pictures are taken.

package dev.monochromatic.musicplayer.wiring

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
import dev.monochromatic.musicplayer.generated.PermissionsPage
import dev.monochromatic.musicplayer.generatedScreenHost
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Test tag of the wide page box. */
private const val WIDE_PAGE_TAG: String = "wide-generated-permissions-page"

/** Width in dp of the embedded Permissions page in the wide Settings right pane. */
private val SHOT_PAGE_WIDTH = 542.dp

/** Height in dp of the wide Settings window. */
private val SHOT_PAGE_HEIGHT = 700.dp

/** Environment variable naming the folder the pictures are written to. */
private const val SHOT_FOLDER_VARIABLE: String = "MUSIC_PLAYER_GENERATED_PERMISSIONS_SHOTS"

/** Draws the wide generated page and writes its picture when the shots folder is named. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PermissionsWideShotsTest {
    /** Compose test fixture for the wide picture. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws the page at [textScale] and writes [name] into the named folder. */
    private fun draw(textScale: Float, name: String) {
        /** Folder to write the picture into, or null when ordinary runs skip files. */
        val folder: String? = System.getenv(SHOT_FOLDER_VARIABLE)
        /** Generated page state with both rows and the wide embedded header inset. */
        val state = generatedPermissionsState().apply {
            embedded.value = true
            header.embeddedStartInset.value = 16f
            musicRow.value = true
            musicStatus.value = PERMISSION_ALLOWED_TEXT
            notificationsStatus.value = PERMISSION_ALLOWED_TEXT
        }
        composeTestRule.setContent {
            /** Density carrying the requested text scale. */
            val inherited = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(inherited.density, textScale)) {
                playerTheme {
                    Box(
                        modifier = Modifier.requiredSize(SHOT_PAGE_WIDTH, SHOT_PAGE_HEIGHT)
                            .testTag(WIDE_PAGE_TAG),
                    ) {
                        generatedScreenHost(fold = flatCrease()) {
                            PermissionsPage(state, Modifier.fillMaxSize())
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        if (folder != null) {
            /** Folder that receives the PNG file. */
            val into = File(folder).apply { mkdirs() }
            File(into, "$name.png").outputStream().use { out ->
                composeTestRule.onNodeWithTag(WIDE_PAGE_TAG, useUnmergedTree = true)
                    .captureToImage().asAndroidBitmap()
                    .compress(Bitmap.CompressFormat.PNG, 100, out)
            }
        }
    }

    /** Draws the wide light picture at 100 percent text. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-xhdpi")
    fun wideLightAtOneHundredPercent() = draw(textScale = 1f, name = "wide-light-100")

    /** Draws the wide dark picture at 100 percent text. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-night-xhdpi")
    fun wideDarkAtOneHundredPercent() = draw(textScale = 1f, name = "wide-dark-100")

    /** Draws the wide light picture at 200 percent text. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-xhdpi")
    fun wideLightAtTwoHundredPercent() = draw(textScale = 2f, name = "wide-light-200")
}
