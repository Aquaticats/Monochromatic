// Draws the folder pane over ordinary invented libraries, light and dark and at large text, and writes each picture
// to a file, so that two builds can be compared byte for byte.
// Skipped unless MUSIC_PLAYER_FOLDER_PANE_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.millionlist

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.wiring.wholeRowsLaidOut
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowLog

/** Text sizes drawn: the default, and the two large ones. */
private val FONT_SCALES: List<Float> = listOf(1f, 1.5f, 2f)

/** Most screens drawn of one list, scrolled one after another. */
private const val MOST_SCROLLS: Int = 8

/** How far the list is scrolled between two pictures. */
private const val SCROLL_STEP_PX: Float = 1_100f

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPaneShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val given = mutableStateOf<List<RailSection>>(emptyList())
    private val current = mutableStateOf<String?>(null)
    private val fontScale = mutableFloatStateOf(1f)

    /** [count] names over the first [letters] letters, every seventh of them long. */
    private fun library(count: Int, letters: Int): List<String> = List(count) { at ->
        val tail: String = if (at % 7 == 3) " and the long way home through the hills" else ""
        "${'A' + at % letters} folder %04d$tail".format(at)
    }

    private fun shoot(into: File, name: String) {
        composeTestRule.waitForIdle()
        File(into, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap().compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    private fun draw(theme: String) {
        val folder: String? = System.getenv("MUSIC_PLAYER_FOLDER_PANE_SHOTS")
        assumeTrue(folder != null)
        val into = File(folder!!).apply { mkdirs() }
        composeTestRule.setContent {
            val density = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(density.density, fontScale.floatValue)) {
                playerTheme {
                    Surface(modifier = Modifier.size(360.dp, 640.dp)) {
                        Box {
                            folderPickerPane(sections = given.value, currentFolder = current.value, onSelectFolder = { })
                        }
                    }
                }
            }
        }
        // Folders and letters: a handful, the desktop's own worked sizes, one past what is laid out at once, and many.
        val libraries: List<Pair<Int, Int>> = listOf(12 to 5, 42 to 1, 167 to 1, 300 to 6, 900 to 1)
        for ((count, letters) in libraries) {
            val names: List<String> = library(count, letters)
            for (scale in FONT_SCALES) {
                composeTestRule.runOnUiThread { given.value = emptyList() }
                composeTestRule.waitForIdle()
                composeTestRule.runOnUiThread { given.value = railFor(listOf("z")) }
                composeTestRule.waitForIdle()
                composeTestRule.runOnUiThread { given.value = emptyList() }
                composeTestRule.waitForIdle()
                ShadowLog.clear()
                composeTestRule.runOnUiThread {
                    fontScale.floatValue = scale
                    current.value = names[count / 2]
                    given.value = railFor(names)
                }
                composeTestRule.waitUntil(120_000) {
                    composeTestRule.onAllNodes(hasText("folder", substring = true), useUnmergedTree = true)
                        .fetchSemanticsNodes().isNotEmpty() && (count <= 256 || wholeRowsLaidOut())
                }
                val label = "$theme-folders$count-letters$letters-text$scale"
                shoot(into, "$label-opened")
                // The first letter's rail cell, which jumps to the top.
                val first = composeTestRule.onNode(hasText("A") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Selected))
                first.performScrollTo()
                first.performClick()
                shoot(into, "$label-scroll0")
                for (step in 1..MOST_SCROLLS) {
                    composeTestRule.onNode(hasScrollToIndexAction())
                        .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, SCROLL_STEP_PX) }
                    shoot(into, "$label-scroll$step")
                }
            }
        }
    }

    @Test
    fun light() {
        draw("light")
    }

    @Test
    fun dark() {
        RuntimeEnvironment.setQualifiers("+night")
        draw("dark")
    }
}
