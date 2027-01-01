// Pictures of the player's round deck button and its opened deck before and after the generated screen replaces
// the hand-drawn one. Skipped unless MUSIC_PLAYER_DECK_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.DECK_BUTTON_TAG
import dev.monochromatic.musicplayer.DeckButtonState
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.queue.PlaybackMode
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifiers of one narrow short window at one physical pixel per dp. */
private const val SHORT_NARROW: String = "w411dp-h430dp-mdpi"

/** Qualifiers of one wide short window at one physical pixel per dp. */
private const val SHORT_WIDE: String = "w891dp-h411dp-mdpi"

/** Directory holding the pictures, or null when they should not be taken. */
private fun shotsFolder(): File? = System.getenv("MUSIC_PLAYER_DECK_SHOTS")?.let { path ->
    File(path).apply { mkdirs() }
}

/** Saves one captured picture under [name] when the folder is given. */
private fun save(root: File, name: String, bitmap: Bitmap) {
    File(root, "$name.png").outputStream().use { out ->
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
    }
}

/** Invented content for the player screen, so no picture names a real song or folder. */
private fun shotModel(): PlayerContentModel = PlayerContentModel(
    sections = emptyList(),
    currentFolder = "Harbour",
    folderTitle = "Harbour",
    entries = flatPage(8),
    deck = TransportDeckModel(
        title = "Night Tide",
        subtitle = "1 of 8",
        positionSec = 42.0,
        durationSec = 215.0,
        playing = true,
        mode = PlaybackMode.IN_ORDER,
        shuffleFolderLabel = "Harbour",
        folderLabel = "Harbour",
    ),
    libraryName = "Music",
    folderOpen = true,
)

/** Renders the real player screen in a short window and saves its closed and open pictures. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class DeckButtonShotsTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(
        prefix: String,
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        /** Output folder, or null when the test is skipped. */
        val folder: File? = shotsFolder()
        assumeTrue(folder != null)
        /** Button state that the player screen opens through its own flag. */
        val state: DeckButtonState = DeckButtonState(restoredShort = null, restoredOpen = false)
        rule.setContent {
            playerTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    CompositionLocalProvider(
                        LocalLayoutDirection provides direction,
                        LocalDensity provides Density(LocalDensity.current.density, fontScale),
                    ) {
                        Box(modifier = Modifier.fillMaxSize()) {
                            playerContent(
                                model = shotModel(),
                                pickerOpen = false,
                                actions = PlayerContentActions(
                                    onToggleFolderPicker = { },
                                    onSelectFolder = { },
                                    onOpen = { },
                                    onSettings = { },
                                    onPlay = { },
                                    deck = TransportDeckActions({ }, { }, { }, { }, { }),
                                ),
                                deckButton = state,
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // The closed picture captures the state the player starts in.
        save(folder!!, "$prefix-closed", rule.onRoot().captureToImage().asAndroidBitmap())
        // Open the deck over the list and let the motion finish.
        rule.onNodeWithTag(DECK_BUTTON_TAG).performClick()
        rule.mainClock.advanceTimeBy(1_000L)
        rule.waitForIdle()
        save(folder, "$prefix-open", rule.onRoot().captureToImage().asAndroidBitmap())
    }

    @Test
    @Config(qualifiers = SHORT_NARROW)
    fun narrowLightAt100() = shoot("narrow-light-100")

    @Test
    @Config(qualifiers = SHORT_NARROW)
    fun narrowDarkAt100() = shoot("narrow-dark-100")

    @Test
    @Config(qualifiers = SHORT_NARROW)
    fun narrowLightAt200() = shoot("narrow-light-200", fontScale = 2f)

    @Test
    @Config(qualifiers = SHORT_WIDE)
    fun wideLightAt100() = shoot("wide-light-100")

    @Test
    @Config(qualifiers = SHORT_NARROW)
    fun narrowLightRightToLeft() = shoot("narrow-light-rtl", direction = LayoutDirection.Rtl)
}
