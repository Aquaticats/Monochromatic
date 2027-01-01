// Temporary picture test for the generated File details dialog, removed after its pictures are taken.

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
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onAllNodes
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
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

private const val NEW_SHOTS_VARIABLE: String = "MUSIC_PLAYER_FILE_DETAILS_NEW_SHOTS"
private const val NEW_AUTHORITY: String = "invented.new.file.details.pictures"
private const val NEW_TRACK_NAME: String = "Lantern Keeper.flac"
private const val NEW_TRACK_FOLDER: String = "Alpha"
private const val NEW_READING_TEXT: String = "Reading the file…"
private const val NEW_UNREADABLE_TEXT: String = "Could not read the file."

private val NEW_FLAT_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedFileDetailsPicturesTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val context: Application = ApplicationProvider.getApplicationContext()
    private val provider: FileDetailsTestProvider = Robolectric.setupContentProvider(
        FileDetailsTestProvider::class.java,
        NEW_AUTHORITY,
    )
    private val track: Track = Track(
        uri = "content://$NEW_AUTHORITY/document/$NEW_TRACK_NAME",
        displayPath = "$NEW_TRACK_FOLDER/$NEW_TRACK_NAME",
    )
    private val gates: MutableList<CountDownLatch> = mutableListOf()

    @Before
    fun setUp() {
        gates.clear()
        loadPlayerLibrary()
        val file = File(context.cacheDir, "new-file-details-pictures.bin")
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

    private fun countShown(text: String): Int = composeTestRule
        .onAllNodes(
            SemanticsMatcher("carries text or description") { node ->
                node.config.getOrNull(SemanticsProperties.Text)?.any { item -> item.text.contains(text) } == true ||
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.any { item -> item.contains(text) } == true
            },
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()
        .size

    private fun capture(
        dark: Boolean,
        textScale: Float,
        rtl: Boolean,
        name: String,
        state: String = "loaded",
    ) {
        val folder: String? = System.getenv(NEW_SHOTS_VARIABLE)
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
                            crease = NEW_FLAT_CREASE,
                        ) { }
                    }
                }
            }
        }
        if (state == "reading") {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(NEW_READING_TEXT) > 0 }
        } else if (state == "unreadable") {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countShown(NEW_UNREADABLE_TEXT) > 0 }
        } else {
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                countShown("Close file details") > 0 && countShown("Format") > 0 && countShown(NEW_READING_TEXT) == 0
            }
        }
        composeTestRule.waitForIdle()
        val bounds: Rect = composeTestRule.onNodeWithTag("card", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val metrics = context.resources.displayMetrics
        println(
            "NEWSHOT $name card=$bounds windowPx=${metrics.widthPixels}x${metrics.heightPixels} " +
                "density=${metrics.density} cardDp=${bounds.width / metrics.density}x${bounds.height / metrics.density}",
        )
        val nodes = composeTestRule.onAllNodes(
            SemanticsMatcher("carries text or description") { node ->
                node.config.getOrNull(SemanticsProperties.Text)?.isNotEmpty() == true ||
                    node.config.getOrNull(SemanticsProperties.ContentDescription)?.isNotEmpty() == true
            },
            useUnmergedTree = true,
        ).fetchSemanticsNodes()
        for (node in nodes.sortedWith(compareBy({ it.boundsInRoot.top }, { it.boundsInRoot.left }))) {
            val spoken = node.config.getOrNull(SemanticsProperties.Text)
                ?.joinToString(separator = "") { item -> item.text }
                .orEmpty()
                .ifEmpty {
                    node.config.getOrNull(SemanticsProperties.ContentDescription)
                        ?.joinToString(separator = " ")
                        .orEmpty()
                }
            if (spoken.isEmpty() || node.boundsInRoot.width <= 0f || node.boundsInRoot.height <= 0f) continue
            val b = node.boundsInRoot
            println(
                "NEWNODE $name " +
                    "x=${"%.1f".format(b.left / metrics.density)} y=${"%.1f".format(b.top / metrics.density)} " +
                    "w=${"%.1f".format(b.width / metrics.density)} h=${"%.1f".format(b.height / metrics.density)} " +
                    "text=${spoken.replace("\n", "\\n").take(60)}",
            )
        }
        if (folder != null) {
            val into = File(folder).apply { mkdirs() }
            File(into, "$name.png").outputStream().use { out ->
                composeTestRule.onNodeWithTag("card", useUnmergedTree = true)
                    .captureToImage().asAndroidBitmap()
                    .compress(Bitmap.CompressFormat.PNG, 100, out)
            }
        }
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "new-loaded-light-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun loadedDark100() = capture(dark = true, textScale = 1f, rtl = false, name = "new-loaded-dark-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedLight200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = false, textScale = 2f, rtl = false, name = "new-loaded-light-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    fun loadedDark200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = true, textScale = 2f, rtl = false, name = "new-loaded-dark-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun loadedRtlLight100() = capture(dark = false, textScale = 1f, rtl = true, name = "new-loaded-rtl-light-100")

    @Test
    @Config(qualifiers = "w1200dp-h800dp-xhdpi")
    fun loadedWideLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "new-loaded-wide-light-100")

    @Test
    @Config(qualifiers = "w1200dp-h800dp-xhdpi")
    fun loadedWideLight200() {
        RuntimeEnvironment.setFontScale(2f)
        capture(dark = false, textScale = 2f, rtl = false, name = "new-loaded-wide-light-200")
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun readingLight100() = capture(dark = false, textScale = 1f, rtl = false, name = "new-reading-light-100", state = "reading")

    @Test
    @Config(qualifiers = "w411dp-h891dp-xxhdpi")
    fun unreadableLight100() = capture(
        dark = false,
        textScale = 1f,
        rtl = false,
        name = "new-unreadable-light-100",
        state = "unreadable",
    )
}
