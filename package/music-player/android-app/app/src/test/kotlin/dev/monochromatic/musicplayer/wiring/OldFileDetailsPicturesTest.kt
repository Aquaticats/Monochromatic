// Temporary picture test for the handwritten File details dialog, removed after its pictures are taken.

package dev.monochromatic.musicplayer.wiring

import android.app.Application
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FILE_DETAILS_DIALOG_TAG
import dev.monochromatic.musicplayer.LimitedProviderCalls
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.fileDetailsDialog
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import java.util.concurrent.CountDownLatch
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val OLD_SHOTS_VARIABLE: String = "MUSIC_PLAYER_FILE_DETAILS_OLD_SHOTS"
private const val OLD_AUTHORITY: String = "invented.old.file.details.pictures"
private const val OLD_TRACK_NAME: String = "Lantern Keeper.flac"
private const val OLD_TRACK_FOLDER: String = "Alpha"
private const val OLD_READING_TEXT: String = "Reading the file…"

private val OLD_FLAT_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class OldFileDetailsPicturesTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val context: Application = ApplicationProvider.getApplicationContext()
    private val provider: FileDetailsTestProvider = Robolectric.setupContentProvider(
        FileDetailsTestProvider::class.java,
        OLD_AUTHORITY,
    )
    private val track: Track = Track(
        uri = "content://$OLD_AUTHORITY/document/$OLD_TRACK_NAME",
        displayPath = "$OLD_TRACK_FOLDER/$OLD_TRACK_NAME",
    )
    private val gates: MutableList<CountDownLatch> = mutableListOf()

    @Before
    fun setUp() {
        gates.clear()
        loadPlayerLibrary()
        val file = File(context.cacheDir, "old-file-details-pictures.bin")
        file.writeText("not an audio file")
        provider.targetFile = file
        provider.openGate = null
        LimitedProviderCalls.limitMs = 30_000L
    }

    @After
    fun tearDown() {
        gates.forEach { gate -> gate.countDown() }
        provider.openGate = null
        provider.targetFile = null
        LimitedProviderCalls.resetForTests()
    }

    private fun gate(): CountDownLatch = CountDownLatch(1).also { gate -> gates.add(gate) }

    private fun capture(
        dark: Boolean,
        textScale: Float,
        rtl: Boolean,
        name: String,
        state: String = "loaded",
    ) {
        val folder: String? = System.getenv(OLD_SHOTS_VARIABLE)
        val readGate = if (state == "reading") gate() else null
        if (state == "reading") {
            provider.openGate = readGate
        }
        if (state == "unreadable") {
            provider.targetFile = null
        }
        composeTestRule.setContent {
            val configuration = Configuration(LocalConfiguration.current).apply {
                uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or
                    if (dark) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
            }
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(inherited.density, textScale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Box(Modifier.fillMaxSize()) {
                        fileDetailsDialog(
                            track = track,
                            measure = TrackMeasure(durationSec = 84.0, peakDbtp = -0.4, peakExact = true),
                            crease = OLD_FLAT_CREASE,
                        ) { }
                    }
                }
            }
        }
        if (state == "reading") {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                composeTestRule.onAllNodesWithText(OLD_READING_TEXT).fetchSemanticsNodes().isNotEmpty()
            }
        } else if (state == "unreadable") {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                composeTestRule.onAllNodesWithText("Could not read the file.").fetchSemanticsNodes().isNotEmpty()
            }
        } else {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                composeTestRule.onAllNodesWithText("Close").fetchSemanticsNodes().isNotEmpty()
            }
        }
        composeTestRule.waitForIdle()
        val bounds: Rect = composeTestRule.onNodeWithTag(FILE_DETAILS_DIALOG_TAG, useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val metrics = context.resources.displayMetrics
        println("OLDSHOT $name card=$bounds windowPx=${metrics.widthPixels}x${metrics.heightPixels} density=${metrics.density}")
        if (folder != null) {
            val into = File(folder).apply { mkdirs() }
            File(into, "$name.png").outputStream().use { out ->
                composeTestRule.onNodeWithTag(FILE_DETAILS_DIALOG_TAG, useUnmergedTree = true)
                    .captureToImage().asAndroidBitmap()
                    .compress(Bitmap.CompressFormat.PNG, 100, out)
            }
        }
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "old-loaded-light-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun loadedDark100() = capture(dark = true, textScale = 1f, rtl = false, name = "old-loaded-dark-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedLight200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = false, textScale = 2f, rtl = false, name = "old-loaded-light-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun loadedDark200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = true, textScale = 2f, rtl = false, name = "old-loaded-dark-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedRtlLight100() = capture(dark = false, textScale = 1f, rtl = true, name = "old-loaded-rtl-light-100")

    @Test
    @Config(qualifiers = "w1200dp-h800dp-xhdpi")
    fun loadedWideLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "old-loaded-wide-light-100")

    @Test
    @Config(qualifiers = "w1200dp-h800dp-xhdpi")
    fun loadedWideLight200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = false, textScale = 2f, rtl = false, name = "old-loaded-wide-light-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun readingLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "old-reading-light-100", state = "reading")

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun unreadableLight100() = capture(
        dark = false,
        textScale = 1f,
        rtl = false,
        name = "old-unreadable-light-100",
        state = "unreadable",
    )
}
