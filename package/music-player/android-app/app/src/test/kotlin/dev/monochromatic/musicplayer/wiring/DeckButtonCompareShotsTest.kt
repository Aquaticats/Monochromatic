// Temporary capture of the old hand-drawn round button and the generated one over every condition the report
// compares: light and dark, 100 and 200 percent text, phone, narrow, wide two panes, right to left, resting, pressed,
// focused, playing, paused, halfway through the opening and opened. Skipped unless MUSIC_PLAYER_DECK_SHOTS names the
// folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.DECK_BUTTON_TAG
import dev.monochromatic.musicplayer.DeckButtonState
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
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

/** Qualifiers of the phone short window. */
private const val PHONE_LIGHT: String = "w411dp-h430dp-mdpi"

/** The phone short window in dark. */
private const val PHONE_DARK: String = "w411dp-h430dp-night-mdpi"

/** Qualifiers of the narrow short window. */
private const val NARROW_LIGHT: String = "w320dp-h430dp-mdpi"

/** The narrow short window in dark. */
private const val NARROW_DARK: String = "w320dp-h430dp-night-mdpi"

/** Qualifiers of the short window that is two panes wide. */
private const val WIDE_LIGHT: String = "w851dp-h411dp-mdpi"

/** The short two-pane window in dark. */
private const val WIDE_DARK: String = "w851dp-h411dp-night-mdpi"

/** Time from a press until the halfway picture, half of the 383 ms travel. */
private const val HALFWAY_MS: Long = 192L

/** One frame of the test clock. */
private const val FRAME_MS: Long = 16L

/** Longer than every part of the motion. */
private const val SETTLED_MS: Long = 1_000L

/** Directory holding the pictures, or null when they should not be taken. */
private fun compareShotsFolder(): File? = System.getenv("MUSIC_PLAYER_DECK_SHOTS")?.let { path ->
    File(path).apply { mkdirs() }
}

/** File name prefix of this run, "old" or "new". */
private fun compareShotsPrefix(): String = System.getenv("MUSIC_PLAYER_DECK_PREFIX") ?: "shot"

/** Saves one captured picture under [name] when the folder is given. */
private fun saveCompareShot(root: File, name: String, bitmap: Bitmap) {
    File(root, "$name.png").outputStream().use { out ->
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
    }
}

/** Invented content for the player screen, so no picture names a real song or folder. */
private fun compareShotModel(playing: Boolean): PlayerContentModel = PlayerContentModel(
    sections = emptyList(),
    currentFolder = "Harbour",
    folderTitle = "Harbour",
    entries = flatPage(8),
    deck = TransportDeckModel(
        title = "Night Tide",
        subtitle = "1 of 8",
        positionSec = 42.0,
        durationSec = 215.0,
        playing = playing,
        mode = PlaybackMode.IN_ORDER,
        shuffleFolderLabel = "Harbour",
        folderLabel = "Harbour",
    ),
    libraryName = "Music",
    folderOpen = true,
)

/** Captures the round button and its card in the conditions the report compares. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_LIGHT)
class DeckButtonCompareShotsTest {
    @get:Rule
    val rule = createComposeRule()

    /** Output folder named by the environment, or null to skip. */
    private val folder: File? = compareShotsFolder()

    /** Name prefix of this run, "old" or "new". */
    private val prefix: String = compareShotsPrefix()

    /** Window's input-mode switch, for the focused picture. */
    private lateinit var inputModes: InputModeManager

    /** Draws the real player screen in the case's direction and text scale. */
    private fun draw(
        playing: Boolean = true,
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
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
                        inputModes = LocalInputModeManager.current
                        Box(modifier = Modifier.fillMaxSize()) {
                            playerContent(
                                model = compareShotModel(playing),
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
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
    }

    /** Writes the drawn window as `<prefix>-<case>-<state>.png` and prints its bounds in dp. */
    private fun capture(caseName: String, stateName: String) {
        /** Folder the pictures go to, or null when the capture is skipped. */
        val target: File = folder ?: return
        /** Drawn pixels of the window. */
        val bitmap = rule.onRoot().captureToImage().asAndroidBitmap()
        saveCompareShot(target, "$prefix-$caseName-$stateName", bitmap)
        /** Bounds of the round button when it is on screen. */
        val button: Rect? = rule.onAllNodes(hasTestTag(DECK_BUTTON_TAG)).fetchSemanticsNodes()
            .firstOrNull { node -> node.layoutInfo.isPlaced }?.boundsInRoot
        /** Bounds of the deck when it is on screen. */
        val deck: Rect? = rule.onAllNodes(hasTestTag(TRANSPORT_DECK_TAG)).fetchSemanticsNodes()
            .firstOrNull { node -> node.layoutInfo.isPlaced }?.boundsInRoot
        val line: String = "MEASURE $prefix-$caseName-$stateName screen=${bitmap.width}x${bitmap.height}" +
            " button=${button?.let { "${it.left},${it.top},${it.right},${it.bottom}" }}" +
            " deck=${deck?.let { "${it.left},${it.top},${it.right},${it.bottom}" }}"
        println(line)
        File(target, "$prefix-measurements.txt").appendText(line + "\n")
    }

    /** Draws the waking states and writes the resting, halfway and opened pictures. */
    private fun shoot(
        caseName: String,
        playing: Boolean = true,
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
        open: Boolean = true,
    ) {
        draw(playing = playing, direction = direction, fontScale = fontScale)
        capture(caseName, "resting")
        if (!open) return
        rule.mainClock.autoAdvance = false
        rule.onNodeWithTag(DECK_BUTTON_TAG).performClick()
        rule.mainClock.advanceTimeByFrame()
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(HALFWAY_MS - FRAME_MS)
        rule.waitForIdle()
        capture(caseName, "halfway")
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        capture(caseName, "open")
    }

    /** Draws the button, asks the keyboard to focus it and writes the focused picture. */
    private fun shootFocused(caseName: String) {
        draw()
        rule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        rule.waitForIdle()
        rule.onNodeWithTag(DECK_BUTTON_TAG).requestFocus()
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(200L)
        rule.waitForIdle()
        capture(caseName, "focused")
    }

    /** Draws the button, holds a finger on it and writes the pressed picture. */
    private fun shootPressed(caseName: String) {
        draw()
        rule.mainClock.autoAdvance = false
        rule.onNodeWithTag(DECK_BUTTON_TAG).performTouchInput { down(center) }
        rule.mainClock.advanceTimeBy(200L)
        rule.waitForIdle()
        capture(caseName, "pressed")
        rule.onNodeWithTag(DECK_BUTTON_TAG).performTouchInput { cancel() }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
    }

    @Test
    fun phoneLight100() = shoot("phone-light-100")

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark100() = shoot("phone-dark-100")

    @Test
    fun phoneLight200() = shoot("phone-light-200", fontScale = 2f)

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark200() = shoot("phone-dark-200", fontScale = 2f)

    @Test
    fun phoneLight100Rtl() = shoot("phone-light-100-rtl", direction = LayoutDirection.Rtl)

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark100Rtl() = shoot("phone-dark-100-rtl", direction = LayoutDirection.Rtl)

    @Test
    fun phoneLight100Paused() = shoot("phone-light-100-paused", playing = false)

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark100Paused() = shoot("phone-dark-100-paused", playing = false)

    @Test
    fun phoneLight100Focused() = shootFocused("phone-light-100")

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark100Focused() = shootFocused("phone-dark-100")

    @Test
    fun phoneLight100Pressed() = shootPressed("phone-light-100")

    @Test
    @Config(qualifiers = PHONE_DARK)
    fun phoneDark100Pressed() = shootPressed("phone-dark-100")

    @Test
    @Config(qualifiers = NARROW_LIGHT)
    fun narrowLight100() = shoot("narrow-light-100")

    @Test
    @Config(qualifiers = NARROW_DARK)
    fun narrowDark100() = shoot("narrow-dark-100")

    @Test
    @Config(qualifiers = NARROW_LIGHT)
    fun narrowLight200() = shoot("narrow-light-200", fontScale = 2f)

    @Test
    @Config(qualifiers = WIDE_LIGHT)
    fun wideLight100() = shoot("wide-light-100")

    @Test
    @Config(qualifiers = WIDE_DARK)
    fun wideDark100() = shoot("wide-dark-100")

    @Test
    @Config(qualifiers = WIDE_LIGHT)
    fun wideLight200() = shoot("wide-light-200", fontScale = 2f)

    @Test
    @Config(qualifiers = WIDE_LIGHT)
    fun wideLight100Rtl() = shoot("wide-light-100-rtl", direction = LayoutDirection.Rtl)
}
