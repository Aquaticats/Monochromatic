// Pictures of the generated Search match and the folder list before and after bold-by-grade changes.
// Skipped unless MUSIC_PLAYER_BOLD_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.graphics.Bitmap
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import dev.monochromatic.musicplayer.core.SearchHighlight
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.searchRoute
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Invented name whose Search match sits in the middle of the title. */
private const val SHOT_NAME: String = "Clé Émilie Chanson"

/** Invented folders whose selected folder and rail cells appear in the picture. */
private val SHOT_FOLDERS: List<String> = listOf("Øystein", "Émilie", "Иван", "Γάμμα", "夜明け", "Aster Vale")

/** Renders the two surfaces once each in light and dark when the output folder is given. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class BoldGradeShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private fun shoot(name: String) {
        val folder: String = System.getenv("MUSIC_PLAYER_BOLD_SHOTS") ?: return
        val into = File(folder).apply { mkdirs() }
        composeTestRule.waitForIdle()
        File(into, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap().compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    private fun drawSearch(name: String) {
        assumeTrue(System.getenv("MUSIC_PLAYER_BOLD_SHOTS") != null)
        val result = SearchResult(
            kind = SearchResultKind.TRACK,
            name = SHOT_NAME,
            parentContext = "Aster Vale",
            indexInLibrary = 1000,
            folderName = "Aster Vale",
            tier = 0,
            nameHighlights = listOf(SearchHighlight(4, 7)),
            parentHighlights = emptyList(),
        )
        composeTestRule.setContent {
            playerTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    searchRoute(
                        creaseWidthPx = null,
                        state = SearchState.Results(items = listOf(result), truncated = false),
                        query = "Émi",
                        onQueryChange = { },
                        onBack = { },
                        onClear = { },
                        onOpenResult = { },
                        currentTrackIndex = null,
                        deck = { },
                        fold = flatCrease(),
                    )
                }
            }
        }
        shoot(name)
    }

    private fun drawFolders(name: String) {
        assumeTrue(System.getenv("MUSIC_PLAYER_BOLD_SHOTS") != null)
        composeTestRule.setContent {
            playerTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    folderPickerPane(
                        sections = railFor(SHOT_FOLDERS),
                        currentFolder = "Иван",
                        onSelectFolder = { },
                    )
                }
            }
        }
        shoot(name)
    }

    @Test
    @Config(qualifiers = COVER_LIGHT)
    fun searchLight() = drawSearch("search-match-middle-light")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun searchDark() = drawSearch("search-match-middle-dark")

    @Test
    @Config(qualifiers = COVER_LIGHT)
    fun folderLight() = drawFolders("folder-list-light")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun folderDark() = drawFolders("folder-list-dark")
}
