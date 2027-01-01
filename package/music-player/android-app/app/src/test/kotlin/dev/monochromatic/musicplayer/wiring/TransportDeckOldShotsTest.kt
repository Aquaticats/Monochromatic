// Pictures of the hand-written transport deck before the generated screen takes its place.
// Skipped unless MUSIC_PLAYER_DECK_SHOTS names the folder the pictures go to.
package dev.monochromatic.musicplayer.wiring

import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.canvasColor
import dev.monochromatic.musicplayer.isPlayerInDarkTheme
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.transportDeck
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Invented folder with letters in two scripts. */
private const val LONG_FOLDER = "夜明けのランタン LANTERN ALBUM vol.3"

/** Invented title long enough to wrap once. */
private const val LONG_TITLE = "A Long Invented Song Title 【春の光】 (Live at the Harbour Theatre)"

/** Width of the narrow picture. */
private val NARROW = 411.dp

/** Width of the wide picture. */
private val WIDE = 891.dp

/** Height of the full picture. */
private val TALL = 891.dp

/** Height of a short window. */
private val SHORT = 240.dp

/** Test that writes the hand-written deck's pictures for later comparison. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class TransportDeckOldShotsTest {
    /** Compose test rule that hosts each picture's deck. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws the hand-written deck of [width] by [height] dp in the current theme and writes it to [name].png. */
    private fun drawShots(
        name: String,
        width: androidx.compose.ui.unit.Dp,
        height: androidx.compose.ui.unit.Dp,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
        bounded: Boolean = false,
    ) {
        /** Folder where the pictures go. */
        val folder: String = System.getenv("MUSIC_PLAYER_DECK_SHOTS") ?: return
        assumeTrue(System.getenv("MUSIC_PLAYER_DECK_SHOTS") != null)
        /** Output folder, made when absent. */
        val into = File(folder).apply { mkdirs() }
        composeTestRule.setContent {
            /** Density of the test screen, with the requested text scale. */
            val density = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(density.density, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    Box(
                        modifier = Modifier.size(width, height).background(canvasColor(dark = isPlayerInDarkTheme())),
                    ) {
                        transportDeck(
                            model = TransportDeckModel(
                                title = LONG_TITLE,
                                folderLabel = LONG_FOLDER,
                                subtitle = "3 of 12",
                                positionSec = 42.0,
                                durationSec = 245.0,
                                playing = true,
                                mode = PlaybackMode.SHUFFLE_PAGE,
                                shuffleFolderLabel = LONG_FOLDER,
                            ),
                            actions = TransportDeckActions(
                                onSeek = { },
                                onPrevious = { },
                                onTogglePlay = { },
                                onNext = { },
                                onSelectMode = { },
                                onRevealFolder = { },
                                onRevealPlaying = { },
                            ),
                            modifier = if (bounded) Modifier.size(width, height) else Modifier,
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        File(into, "$name.png").outputStream().use { out ->
            composeTestRule.onNodeWithTag(TRANSPORT_DECK_TAG).captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    @Test
    fun light100Narrow() = drawShots("old-light-100-narrow", NARROW, TALL)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100Narrow() = drawShots("old-dark-100-narrow", NARROW, TALL)

    @Test
    fun light200Narrow() = drawShots("old-light-200-narrow", NARROW, TALL, fontScale = 2f)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark200Narrow() = drawShots("old-dark-200-narrow", NARROW, TALL, fontScale = 2f)

    @Test
    fun light100Wide() = drawShots("old-light-100-wide", WIDE, TALL)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100Wide() = drawShots("old-dark-100-wide", WIDE, TALL)

    @Test
    fun light100NarrowRtl() = drawShots("old-light-100-narrow-rtl", NARROW, TALL, direction = LayoutDirection.Rtl)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100NarrowRtl() = drawShots("old-dark-100-narrow-rtl", NARROW, TALL, direction = LayoutDirection.Rtl)

    @Test
    fun light100Short() = drawShots("old-light-100-short", NARROW, SHORT, bounded = true)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100Short() = drawShots("old-dark-100-short", NARROW, SHORT, bounded = true)
}
