// Temporary picture capture of the player panel, skipped unless MUSIC_PLAYER_DECK_SHOTS names the folder the
// pictures go to. The same file draws the hand-written deck and the generated one across the conditions the
// report compares; it is removed when the comparison ends.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.LocalPaneEndClearance
import dev.monochromatic.musicplayer.LocalPaneStartClearance
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.canvasColor
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.isPlayerInDarkTheme
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.transportDeck
import java.io.File
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder the pictures go to, or unset to skip the capture. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_DECK_SHOTS"

/** Environment variable naming the file prefix, "old" or "new". */
private const val SHOTS_PREFIX_VARIABLE: String = "MUSIC_PLAYER_DECK_PREFIX"

/** Qualifiers of the folded cover in light: 411 dp wide, 3 px per dp. */
private const val COVER_LIGHT_QUALIFIERS: String = "w411dp-h891dp-xxhdpi"

/** Qualifiers of a narrow phone in light: 320 dp wide, 2 px per dp. */
private const val NARROW_LIGHT_QUALIFIERS: String = "w320dp-h640dp-xhdpi"

/** Qualifiers of the unfolded inner panel in light: 851 dp wide, 3 px per dp. */
private const val WIDE_LIGHT_QUALIFIERS: String = "w851dp-h700dp-xxhdpi"

/** Test tag of the stage box the picture captures. */
private const val STAGE_TAG: String = "deck-compare-stage"

/** Invented short folder name. */
private const val FOLDER: String = "Aster Vale"

/** Invented long folder name, cut in the Shuffle segment at narrow widths. */
private const val LONG_FOLDER: String = "Aster Vale Studio and the Lantern Album"

/** Invented short title. */
private const val SHORT_TITLE: String = "Snow in the Harbour"

/** Invented title long enough to wrap onto a second line. */
private const val LONG_TITLE: String = "A Long Invented Song Title at the Harbour Theatre (Live)"

/** Height in dp of a phone-width stage. */
private val PHONE_STAGE_HEIGHT: Dp = 560.dp

/** Height in dp of a narrow stage. */
private val NARROW_STAGE_HEIGHT: Dp = 640.dp

/** Height in dp of a wide stage. */
private val WIDE_STAGE_HEIGHT: Dp = 700.dp

/** Time to let the 150 ms check animation finish before the picture is taken. */
private const val SETTLE_MS: Long = 500L

/** Renders the player panel once per condition and writes a PNG plus bounds per case into the named folder. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT_QUALIFIERS)
class DeckCompareShotsTest {
    /** Compose rule that hosts each case's panel. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Output folder named by the environment, or null to skip. */
    private val folder: File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { name ->
        File(name).apply { mkdirs() }
    }

    /** File name prefix of this run, "old" or "new". */
    private val prefix: String = System.getenv(SHOTS_PREFIX_VARIABLE) ?: "shot"

    /** Bounds lines of every case of this run, written once at the end of each case. */
    private val measurements: MutableList<String> = mutableListOf()

    /** Clears the measurements file of any earlier run in the same folder. */
    @Before
    fun resetMeasurements() {
        folder?.let { File(it, "$prefix-measurements.txt").writeText("") }
    }

    /** Returns the same configuration turned to night, for the dark pictures. */
    private fun nightConfiguration(context: Context): Configuration =
        Configuration(context.resources.configuration).apply {
            uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_YES
        }

    /** Builds one invented playback snapshot for [mode] and the given switches. */
    private fun model(
        mode: PlaybackMode = PlaybackMode.SHUFFLE_PAGE,
        title: String = SHORT_TITLE,
        folderLabel: String = FOLDER,
        subtitle: String = "3 of 12",
        positionSec: Double = 42.0,
        durationSec: Double = 245.0,
        playing: Boolean = true,
        shuffleFolderLabel: String = folderLabel,
        outputMissing: Boolean = false,
        enabled: Boolean = true,
    ): TransportDeckModel = TransportDeckModel(
        title = title,
        subtitle = subtitle,
        positionSec = positionSec,
        durationSec = durationSec,
        playing = playing,
        mode = mode,
        shuffleFolderLabel = shuffleFolderLabel,
        folderLabel = folderLabel,
        outputMissing = outputMissing,
        enabled = enabled,
    )

    /** Silent actions: the pictures never press anything. */
    private val actions = TransportDeckActions(
        onSeek = { },
        onPrevious = { },
        onTogglePlay = { },
        onNext = { },
        onSelectMode = { },
        onRevealFolder = { },
        onRevealPlaying = { },
    )

    /** Draws the panel of [model] on a stage of [stageWidth] by [stageHeight] dp and records its bounds. */
    private fun drawCase(
        name: String,
        model: TransportDeckModel,
        stageWidth: Dp,
        stageHeight: Dp,
        deckWidth: Dp = stageWidth,
        fontScale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
        dark: Boolean = false,
        anchoredBottom: Boolean = false,
        band: TabletopBand? = null,
        startClearanceDp: Float = 0f,
        endClearanceDp: Float = 0f,
    ) {
        /** Output folder, checked before any drawing so a plain suite run skips the case. */
        val target: File = folder ?: return
        /** Application context whose configuration carries the day or night appearance. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** Configuration handed to the composition, night for the dark pictures. */
        val configuration: Configuration = if (dark) nightConfiguration(context) else context.resources.configuration
        composeTestRule.setContent {
            /** Density of the test window, keeping its pixels per dp at the case's text scale. */
            val density = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(density.density, fontScale),
                LocalLayoutDirection provides direction,
                LocalTabletopBand provides band,
                LocalPaneStartClearance provides startClearanceDp.dp,
                LocalPaneEndClearance provides endClearanceDp.dp,
            ) {
                playerTheme {
                    Box(
                        modifier = Modifier
                            .requiredSize(stageWidth, stageHeight)
                            .background(canvasColor(dark = isPlayerInDarkTheme()))
                            .testTag(STAGE_TAG),
                    ) {
                        Box(
                            modifier = if (anchoredBottom) {
                                Modifier.align(Alignment.BottomStart)
                            } else {
                                Modifier.align(Alignment.TopStart)
                            },
                        ) {
                            transportDeck(
                                model = model,
                                actions = actions,
                                modifier = Modifier.width(deckWidth),
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(SETTLE_MS)
        composeTestRule.waitForIdle()
        /** Drawn pixels of the case's stage. */
        val bitmap = composeTestRule.onNodeWithTag(STAGE_TAG, useUnmergedTree = true)
            .captureToImage().asAndroidBitmap()
        File(target, "$prefix-$name.png").outputStream().use { out ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        }
        /** Pixels per dp of this picture, from its stage width. */
        val pxPerDp: Float = bitmap.width / stageWidth.value
        /** Deck bounds in dp of this picture. */
        val deck = composeTestRule.onNodeWithTag(TRANSPORT_DECK_TAG, useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        measurements.add(
            "case=$name stagePx=${bitmap.width}x${bitmap.height} pxPerDp=$pxPerDp " +
                "deckDp=(${deck.left / pxPerDp},${deck.top / pxPerDp}," +
                "${deck.right / pxPerDp},${deck.bottom / pxPerDp}) " +
                "deckW=${(deck.right - deck.left) / pxPerDp} deckH=${(deck.bottom - deck.top) / pxPerDp}",
        )
        /** Semantics tree of the drawn panel, flattened for the bounds lines below. */
        val root = composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode()
        fun walk(node: SemanticsNode, depth: Int) {
            val config = node.config
            val text = config.getOrNull(SemanticsProperties.Text)?.joinToString("") { it.text }.orEmpty()
            val description = config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(" ").orEmpty()
            val role = config.getOrNull(SemanticsProperties.Role)?.toString().orEmpty()
            val selected = config.getOrNull(SemanticsProperties.Selected)?.toString().orEmpty()
            val tag = config.getOrNull(SemanticsProperties.TestTag).orEmpty()
            val disabled = config.getOrNull(SemanticsProperties.Disabled) != null
            if (text.isNotEmpty() || description.isNotEmpty() || tag.isNotEmpty()) {
                val b = node.boundsInRoot
                measurements.add(
                    "  node d=$depth tag='$tag' text='$text' desc='$description' role=$role selected=$selected " +
                        "disabled=$disabled boundsDp=(${b.left / pxPerDp},${b.top / pxPerDp}," +
                        "${b.right / pxPerDp},${b.bottom / pxPerDp})",
                )
            }
            node.children.forEach { walk(it, depth + 1) }
        }
        walk(root, 0)
        File(target, "$prefix-measurements.txt").appendText(measurements.joinToString("\n") + "\n")
        measurements.clear()
    }

    /** Draws the panel on a wide stage of two panes, the deck docked at the foot of the left one. */
    private fun drawPanesCase(
        name: String,
        model: TransportDeckModel,
        fontScale: Float = 1f,
        dark: Boolean = false,
        endClearanceDp: Float = 0f,
    ) {
        /** Output folder, checked before any drawing so a plain suite run skips the case. */
        val target: File = folder ?: return
        /** Application context whose configuration carries the day or night appearance. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** Configuration handed to the composition, night for the dark pictures. */
        val configuration: Configuration = if (dark) nightConfiguration(context) else context.resources.configuration
        composeTestRule.setContent {
            /** Density of the test window, keeping its pixels per dp at the case's text scale. */
            val density = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(density.density, fontScale),
                LocalPaneEndClearance provides endClearanceDp.dp,
            ) {
                playerTheme {
                    Row(
                        modifier = Modifier
                            .requiredSize(851.dp, WIDE_STAGE_HEIGHT)
                            .background(canvasColor(dark = isPlayerInDarkTheme()))
                            .testTag(STAGE_TAG),
                    ) {
                        Box(modifier = Modifier.width(425.dp).fillMaxHeight()) {
                            Box(modifier = Modifier.align(Alignment.BottomStart)) {
                                transportDeck(
                                    model = model,
                                    actions = actions,
                                    modifier = Modifier.width(425.dp),
                                )
                            }
                        }
                        Box(modifier = Modifier.width(1.dp).fillMaxHeight().background(canvasColor(dark = true)))
                        Box(modifier = Modifier.weight(1f).fillMaxHeight())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(SETTLE_MS)
        composeTestRule.waitForIdle()
        /** Drawn pixels of the case's stage. */
        val bitmap = composeTestRule.onNodeWithTag(STAGE_TAG, useUnmergedTree = true)
            .captureToImage().asAndroidBitmap()
        File(target, "$prefix-$name.png").outputStream().use { out ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        }
        /** Pixels per dp of this picture, from its stage width. */
        val pxPerDp: Float = bitmap.width / 851f
        /** Deck bounds in dp of this picture. */
        val deck = composeTestRule.onNodeWithTag(TRANSPORT_DECK_TAG, useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        File(target, "$prefix-measurements.txt").appendText(
            "case=$name stagePx=${bitmap.width}x${bitmap.height} pxPerDp=$pxPerDp " +
                "deckDp=(${deck.left / pxPerDp},${deck.top / pxPerDp}," +
                "${deck.right / pxPerDp},${deck.bottom / pxPerDp}) " +
                "deckW=${(deck.right - deck.left) / pxPerDp} deckH=${(deck.bottom - deck.top) / pxPerDp}\n",
        )
    }

    /** Captures the playing panel on a phone in light at 100 percent text. */
    @Test
    fun phoneLight100() = drawCase("phone-light-100", model(), 411.dp, PHONE_STAGE_HEIGHT)

    /** Captures the playing panel on a phone in dark at 100 percent text. */
    @Test
    fun phoneDark100() = drawCase("phone-dark-100", model(), 411.dp, PHONE_STAGE_HEIGHT, dark = true)

    /** Captures the playing panel on a phone in light at 200 percent text. */
    @Test
    fun phoneLight200() = drawCase("phone-light-200", model(), 411.dp, PHONE_STAGE_HEIGHT, fontScale = 2f)

    /** Captures the playing panel on a phone in dark at 200 percent text. */
    @Test
    fun phoneDark200() =
        drawCase("phone-dark-200", model(), 411.dp, PHONE_STAGE_HEIGHT, fontScale = 2f, dark = true)

    /** Captures the paused panel on a phone in light. */
    @Test
    fun pausedLight100() = drawCase("paused-light-100", model(playing = false), 411.dp, PHONE_STAGE_HEIGHT)

    /** Captures the panel right to left on a phone in light. */
    @Test
    fun phoneLightRtl() =
        drawCase("phone-light-rtl", model(), 411.dp, PHONE_STAGE_HEIGHT, direction = LayoutDirection.Rtl)

    /** Captures the panel right to left on a phone in dark. */
    @Test
    fun phoneDarkRtl() = drawCase(
        "phone-dark-rtl", model(), 411.dp, PHONE_STAGE_HEIGHT,
        direction = LayoutDirection.Rtl, dark = true,
    )

    /** Captures the narrow panel in light at 100 percent text. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun narrowLight100() = drawCase("narrow-light-100", model(), 320.dp, NARROW_STAGE_HEIGHT)

    /** Captures the narrow panel in dark at 100 percent text. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun narrowDark100() = drawCase("narrow-dark-100", model(), 320.dp, NARROW_STAGE_HEIGHT, dark = true)

    /** Captures the narrow panel in light at 200 percent text. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun narrowLight200() =
        drawCase("narrow-light-200", model(), 320.dp, NARROW_STAGE_HEIGHT, fontScale = 2f)

    /** Captures the wide panel in light at 100 percent text. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun wideLight100() = drawCase("wide-light-100", model(), 851.dp, WIDE_STAGE_HEIGHT)

    /** Captures the wide panel in dark at 100 percent text. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun wideDark100() = drawCase("wide-dark-100", model(), 851.dp, WIDE_STAGE_HEIGHT, dark = true)

    /** Captures the Repeat order selected on a phone. */
    @Test
    fun modeRepeatPhone() =
        drawCase("mode-repeat-phone", model(mode = PlaybackMode.REPEAT), 411.dp, PHONE_STAGE_HEIGHT)

    /** Captures the In order selected on a phone. */
    @Test
    fun modeInOrderPhone() =
        drawCase("mode-inorder-phone", model(mode = PlaybackMode.IN_ORDER), 411.dp, PHONE_STAGE_HEIGHT)

    /** Captures the Shuffle all order selected on a phone. */
    @Test
    fun modeShuffleAllPhone() =
        drawCase("mode-shuffleall-phone", model(mode = PlaybackMode.SHUFFLE_ALL), 411.dp, PHONE_STAGE_HEIGHT)

    /** Captures the Repeat order selected on a narrow phone. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun modeRepeatNarrow() = drawCase(
        "mode-repeat-narrow", model(mode = PlaybackMode.REPEAT), 320.dp, NARROW_STAGE_HEIGHT,
    )

    /** Captures the In order selected on a narrow phone. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun modeInOrderNarrow() = drawCase(
        "mode-inorder-narrow", model(mode = PlaybackMode.IN_ORDER), 320.dp, NARROW_STAGE_HEIGHT,
    )

    /** Captures the Shuffle all order selected on a narrow phone. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun modeShuffleAllNarrow() = drawCase(
        "mode-shuffleall-narrow", model(mode = PlaybackMode.SHUFFLE_ALL), 320.dp, NARROW_STAGE_HEIGHT,
    )

    /** Captures the panel with nothing playing on a phone in light. */
    @Test
    fun nothingPhoneLight() = drawCase(
        "nothing-phone-light",
        model(
            title = "", folderLabel = "", subtitle = "", positionSec = 0.0, durationSec = 0.0,
            playing = false, mode = PlaybackMode.IN_ORDER, shuffleFolderLabel = "", enabled = false,
        ),
        411.dp, PHONE_STAGE_HEIGHT,
    )

    /** Captures the panel with nothing playing, in dark, at 200 percent text. */
    @Test
    fun nothingDark200() = drawCase(
        "nothing-dark-200",
        model(
            title = "", folderLabel = "", subtitle = "", positionSec = 0.0, durationSec = 0.0,
            playing = false, mode = PlaybackMode.IN_ORDER, shuffleFolderLabel = "", enabled = false,
        ),
        411.dp, PHONE_STAGE_HEIGHT, fontScale = 2f, dark = true,
    )

    /** Captures a song of unknown length on a phone in light. */
    @Test
    fun unknownLengthPhone() = drawCase(
        "unknown-phone-light", model(positionSec = 0.0, durationSec = 0.0), 411.dp, PHONE_STAGE_HEIGHT,
    )

    /** Captures a song of unknown length on a narrow phone in dark at 200 percent text. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun unknownLengthNarrowDark200() = drawCase(
        "unknown-narrow-dark-200", model(positionSec = 0.0, durationSec = 0.0),
        320.dp, NARROW_STAGE_HEIGHT, fontScale = 2f, dark = true,
    )

    /** Captures a long title that takes two lines on a phone in light. */
    @Test
    fun longTitlePhone() = drawCase(
        "long-phone-light-100",
        model(title = LONG_TITLE, folderLabel = LONG_FOLDER),
        411.dp, PHONE_STAGE_HEIGHT,
    )

    /** Captures a long title that takes two lines on a phone in dark at 200 percent text. */
    @Test
    fun longTitleDark200() = drawCase(
        "long-phone-dark-200",
        model(title = LONG_TITLE, folderLabel = LONG_FOLDER),
        411.dp, PHONE_STAGE_HEIGHT, fontScale = 2f, dark = true,
    )

    /** Captures a long title that takes two lines on a narrow phone in light. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun longTitleNarrow() = drawCase(
        "long-narrow-light-100",
        model(title = LONG_TITLE, folderLabel = LONG_FOLDER),
        320.dp, NARROW_STAGE_HEIGHT,
    )

    /** Captures the panel with no sound output on a phone in light. */
    @Test
    fun noOutputPhone() = drawCase(
        "output-phone-light-100", model(outputMissing = true), 411.dp, PHONE_STAGE_HEIGHT,
    )

    /** Captures the panel with no sound output on a narrow phone in dark. */
    @Test
    @Config(qualifiers = NARROW_LIGHT_QUALIFIERS)
    fun noOutputNarrowDark() = drawCase(
        "output-narrow-dark-100", model(outputMissing = true), 320.dp, NARROW_STAGE_HEIGHT, dark = true,
    )

    /** Captures the panel with no sound output on a phone in light at 200 percent text. */
    @Test
    fun noOutputPhone200() = drawCase(
        "output-phone-light-200", model(outputMissing = true), 411.dp, PHONE_STAGE_HEIGHT, fontScale = 2f,
    )

    /** Captures both panes with the deck docked in the left pane in light. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun panesLeftLight() = drawPanesCase("panes-left-light-100", model())

    /** Captures both panes with the deck docked in the left pane, in dark at 200 percent text. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun panesLeftDark200() = drawPanesCase("panes-left-dark-200", model(), fontScale = 2f, dark = true)

    /** Captures both panes with a lying fold's clearance at the left pane's end edge. */
    @Test
    @Config(qualifiers = WIDE_LIGHT_QUALIFIERS)
    fun panesLeftClearance() = drawPanesCase("panes-left-clearance24", model(), endClearanceDp = 24f)

    /** Captures the half-folded phone, the lying fold's band across the deck's heading. */
    @Test
    fun halfFoldedLight() = drawCase(
        "half-folded-light-100", model(), 411.dp, 891.dp,
        anchoredBottom = true, band = TabletopBand(topPx = 2050, bottomPx = 2160),
    )

    /** Captures the half-folded phone in dark. */
    @Test
    fun halfFoldedDark() = drawCase(
        "half-folded-dark-100", model(), 411.dp, 891.dp,
        anchoredBottom = true, dark = true, band = TabletopBand(topPx = 2050, bottomPx = 2160),
    )
}
