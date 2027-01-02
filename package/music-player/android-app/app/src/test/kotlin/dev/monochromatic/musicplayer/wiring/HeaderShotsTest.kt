// Pictures of the player's top bars before and after the generated headers replace the hand-written drawing:
// cover in light and dark, at 100 and 200 percent text, narrow and wide, right to left, and with a long title;
// the two unfolded pane headers in the same modes.
// Skipped unless MUSIC_PLAYER_HEADER_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.unfoldedFoldersHeader
import dev.monochromatic.musicplayer.unfoldedTrackHeader
import androidx.test.core.app.ApplicationProvider
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Test tag of the stage box the picture captures. */
private const val STAGE_TAG: String = "header-shot-stage"

/** Narrow window width in dp of a folded phone. */
private const val NARROW_DP: Int = 360

/** Wide window width in dp. */
private const val WIDE_DP: Int = 700

/** Height of the picture stage in dp. */
private const val STAGE_HEIGHT_DP: Int = 240

/** Invented folder name that fits every tested layout. */
private const val FOLDER: String = "Aster Vale"

/** Invented folder name that is cut beside the Open action at the narrow width. */
private const val LONG_FOLDER: String = "Aster Vale Studio and the long way home"

/** Cover width where the middle folder fits beside the short Open word alone (D226). */
private const val SHORT_FORM_DP: Int = 420

/** Invented folder name that fits beside the short Open word at the short width. */
private const val SHORT_FORM_FOLDER: String = "Aster Vale Records"

/** App theme window qualifiers wide enough for every stage, light. */
private const val LIGHT_WINDOW: String = "w1200dp-h400dp-mdpi"

/** Font scale of the 200 percent pictures. */
private const val DOUBLE_TEXT_SCALE: Float = 2f

/** Renders the headers once each and writes a PNG per case into the folder `MUSIC_PLAYER_HEADER_SHOTS` names. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = LIGHT_WINDOW)
class HeaderShotsTest {
    /** Compose rule that hosts each case's picture. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Returns the output folder, or skips the case when the environment names none. */
    private fun outputFolder(): File {
        /** Folder the environment names for the pictures. */
        val folder: String = System.getenv("MUSIC_PLAYER_HEADER_SHOTS").orEmpty()
        assumeTrue("MUSIC_PLAYER_HEADER_SHOTS is not set", folder.isNotEmpty())
        return File(folder).apply { mkdirs() }
    }

    /** Writes the captured stage node to `name.png` in [folder]. */
    private fun shoot(folder: File, name: String) {
        composeTestRule.waitForIdle()
        File(folder, "$name.png").outputStream().use { out ->
            composeTestRule.onNodeWithTag(STAGE_TAG, useUnmergedTree = true)
                .captureToImage()
                .asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Draws the cover top row at [widthDp], [fontScale] and [direction] in the app theme. */
    private fun drawCover(
        widthDp: Int,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
        title: String = FOLDER,
        dark: Boolean = false,
    ) {
        /** Application context whose configuration carries the day or night appearance. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** Configuration handed to the composition, night for the dark pictures. */
        val configuration: Configuration = if (dark) nightConfiguration(context) else context.resources.configuration
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(1f, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    Box(
                        modifier = Modifier
                            .requiredSize(widthDp.dp, STAGE_HEIGHT_DP.dp)
                            .background(MaterialTheme.colorScheme.surface)
                            .testTag(STAGE_TAG),
                    ) {
                        Column(modifier = Modifier.fillMaxSize()) {
                            coverTopRow(
                                folderTitle = title,
                                pickerOpen = false,
                                onToggleFolderPicker = { },
                                onOpen = { },
                                onSettings = { },
                                onSearch = { },
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            }
        }
    }

    /** Draws both unfolded pane headers side by side at [paneWidthDp], [fontScale] and [direction]. */
    private fun drawUnfolded(
        paneWidthDp: Int,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
        title: String = FOLDER,
        dark: Boolean = false,
    ) {
        /** Application context whose configuration carries the day or night appearance. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** Configuration handed to the composition, night for the dark pictures. */
        val configuration: Configuration = if (dark) nightConfiguration(context) else context.resources.configuration
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(1f, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    Row(
                        modifier = Modifier
                            .requiredSize((2 * paneWidthDp).dp, STAGE_HEIGHT_DP.dp)
                            .background(MaterialTheme.colorScheme.surface)
                            .testTag(STAGE_TAG),
                    ) {
                        Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                            unfoldedFoldersHeader(title = title, onOpen = { })
                        }
                        Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                            unfoldedTrackHeader(folderTitle = title, onSettings = { }, onSearch = { })
                        }
                    }
                }
            }
        }
    }

    @Test
    fun coverNarrowLight() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP)
        shoot(folder, "cover-narrow-light-100")
    }

    @Test
    fun coverNarrowDark() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP, dark = true)
        shoot(folder, "cover-narrow-dark-100")
    }

    @Test
    fun coverNarrowText200() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP, fontScale = DOUBLE_TEXT_SCALE)
        shoot(folder, "cover-narrow-light-200")
    }

    @Test
    fun coverWideLight() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(WIDE_DP)
        shoot(folder, "cover-wide-light-100")
    }

    @Test
    fun coverWideDark() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(WIDE_DP, dark = true)
        shoot(folder, "cover-wide-dark-100")
    }

    @Test
    fun coverWideText200() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(WIDE_DP, fontScale = DOUBLE_TEXT_SCALE)
        shoot(folder, "cover-wide-light-200")
    }

    @Test
    fun coverNarrowRightToLeft() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP, direction = LayoutDirection.Rtl)
        shoot(folder, "cover-narrow-light-100-rtl")
    }

    @Test
    fun coverNarrowLongTitle() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP, title = LONG_FOLDER)
        shoot(folder, "cover-narrow-light-100-long-title")
    }

    @Test
    fun coverOpenFolderForm() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(WIDE_DP, title = SHORT_FORM_FOLDER)
        shoot(folder, "cover-open-folder-form")
    }

    @Test
    fun coverOpenShortForm() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(SHORT_FORM_DP, title = SHORT_FORM_FOLDER)
        shoot(folder, "cover-open-short-form")
    }

    @Test
    fun coverOpenPictureForm() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawCover(NARROW_DP, title = LONG_FOLDER)
        shoot(folder, "cover-open-picture-form")
    }

    @Test
    fun unfoldedNarrowLight() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(NARROW_DP)
        shoot(folder, "unfolded-narrow-light-100")
    }

    @Test
    fun unfoldedNarrowDark() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(NARROW_DP, dark = true)
        shoot(folder, "unfolded-narrow-dark-100")
    }

    @Test
    fun unfoldedNarrowText200() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(NARROW_DP, fontScale = DOUBLE_TEXT_SCALE)
        shoot(folder, "unfolded-narrow-light-200")
    }

    @Test
    fun unfoldedWideLight() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(WIDE_DP)
        shoot(folder, "unfolded-wide-light-100")
    }

    @Test
    fun unfoldedWideDark() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(WIDE_DP, dark = true)
        shoot(folder, "unfolded-wide-dark-100")
    }

    @Test
    fun unfoldedWideText200() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(WIDE_DP, fontScale = DOUBLE_TEXT_SCALE)
        shoot(folder, "unfolded-wide-light-200")
    }

    @Test
    fun unfoldedNarrowRightToLeft() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(NARROW_DP, direction = LayoutDirection.Rtl)
        shoot(folder, "unfolded-narrow-light-100-rtl")
    }

    @Test
    fun unfoldedNarrowLongTitle() {
        /** Output folder of the run. */
        val folder = outputFolder()
        drawUnfolded(NARROW_DP, title = LONG_FOLDER)
        shoot(folder, "unfolded-narrow-light-100-long-title")
    }

    /** Returns the night configuration of [context], as the app reads it when the system turns dark. */
    private fun nightConfiguration(context: Context): Configuration = Configuration(context.resources.configuration).apply {
        uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_YES
    }
}
