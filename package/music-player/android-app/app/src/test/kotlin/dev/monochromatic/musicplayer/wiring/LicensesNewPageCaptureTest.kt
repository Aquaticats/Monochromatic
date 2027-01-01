// Temporary capture and timing of the generated Licenses page before this file is removed again.
// It writes PNG pictures of every state and the opening time with the same long notice text, into the folder named
// by MUSIC_PLAYER_LICENSES_SHOTS. The file is removed again before the change lands.

package dev.monochromatic.musicplayer.wiring

import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import dev.monochromatic.musicplayer.generated.LicensesPage
import dev.monochromatic.musicplayer.generated.LicensesPageState
import dev.monochromatic.musicplayer.generatedScreenHost
import dev.monochromatic.musicplayer.licenseNoticeBlocks
import dev.monochromatic.musicplayer.licensesRoute
import dev.monochromatic.musicplayer.core.LICENSES_FAILED_TEXT
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CompletableDeferred
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures and timings. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_LICENSES_SHOTS"

/** Invented notice text in the real file's format, short enough for a single screen. */
private val PICTURE_NOTICES: String = """
========================================
Invented Player 0.0.0 for Android: license notices
========================================

This invented file lists the licenses of an invented player and of nothing else that anyone has made.
Its lines are wrapped the way the real file wraps prose, so the page joins them into one paragraph.
It has a second line so a reader can see the paragraph join across a line break.

========================================
Android libraries (2 artifacts)
========================================

Under Apache-2.0: 2 artifacts
----------------------------------------

invented.example:inventedlib:1.0.0
another.example:secondlib:2.0.0

Invented paragraph one says nothing true about any license, and it is long enough to wrap on a narrow screen.
Its second line is also long enough to count as a wrapped line of prose in the page's reader.
end of paragraph one

========================================
Another section heading
========================================

More invented prose follows to fill the page so the list extends past the bottom of the screen and the scrollbar shows.
""".trimStart()

/** Long invented notice text for the opening timing: 40,000 lines in the real file's section and paragraph shape. */
private val BIG_NOTICES: String = buildString {
    appendLine("========================================")
    appendLine("First entry")
    appendLine("========================================")
    appendLine()
    repeat(1_200) { section ->
        appendLine("========================================")
        appendLine("Invented section $section")
        appendLine("========================================")
        appendLine()
        appendLine("under-invented-license: invented-artifact-$section")
        appendLine("----------------------------------------")
        appendLine()
        repeat(7) { paragraph ->
            appendLine("Invented paragraph $paragraph of section $section says nothing true about any license at all.")
            appendLine("Its second line is also long enough to count as a wrapped line of prose in the page's reader.")
            appendLine("end of paragraph $paragraph of section $section")
            appendLine()
        }
    }
}

/** Draws the generated Licenses page in the named states and times its opening. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LicensesNewPageCaptureTest {
    /** Hosts each rendered page. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** The folder the run named for pictures and timings, or null when this run asked for none. */
    private fun shotsFolder(): File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { folder ->
        File(folder).apply { mkdirs() }
    }

    /** Writes the root image as a PNG file under the shots folder. */
    private fun capture(name: String) {
        val folder = shotsFolder() ?: return
        File(folder, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Draws the generated page with [readNotices] in the requested appearance and scale and waits for [waitText]. */
    private fun show(
        dark: Boolean,
        textScale: Float,
        rtl: Boolean,
        embedded: Boolean,
        readNotices: suspend () -> String,
        waitText: String? = null,
    ) {
        /** Back action passed to an unembedded page. */
        val noAction: () -> Unit = { }
        /** Null in the wide embedded form, as the real host passes. */
        val backAction: (() -> Unit)? = if (embedded) null else noAction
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
                    Box(modifier = Modifier.fillMaxSize()) {
                        licensesRoute(
                            readNotices = readNotices,
                            onBack = backAction,
                            modifier = Modifier.fillMaxSize(),
                            fold = flatCrease(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        if (waitText != null) {
            composeTestRule.waitUntil(timeoutMillis = 60_000) {
                composeTestRule.onAllNodesWithText(waitText, substring = true).fetchSemanticsNodes().isNotEmpty()
            }
        }
    }

    /** Draws the loaded page with settings selected by the test's own qualifiers. */
    private fun loadedPicture(name: String, dark: Boolean, textScale: Float, rtl: Boolean, embedded: Boolean) {
        show(dark = dark, textScale = textScale, rtl = rtl, embedded = embedded, readNotices = { PICTURE_NOTICES }, waitText = "Android libraries (2 artifacts)")
        capture(name)
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun darkNarrowLoaded() = loadedPicture("new-narrow-dark-100", dark = true, textScale = 1f, rtl = false, embedded = false)

    @Test
    fun lightNarrowLoaded() = loadedPicture("new-narrow-light-100", dark = false, textScale = 1f, rtl = false, embedded = false)

    @Test
    fun lightNarrowTwoHundred() = loadedPicture("new-narrow-light-200", dark = false, textScale = 2f, rtl = false, embedded = false)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun darkNarrowTwoHundred() = loadedPicture("new-narrow-dark-200", dark = true, textScale = 2f, rtl = false, embedded = false)

    @Test
    fun rightToLeftLoaded() = loadedPicture("new-narrow-rtl-light-100", dark = false, textScale = 1f, rtl = true, embedded = false)

    @Test
    @Config(qualifiers = "w542dp-h700dp-xhdpi")
    fun wideLightLoaded() = loadedPicture("new-wide-light-100", dark = false, textScale = 1f, rtl = false, embedded = true)

    @Test
    @Config(qualifiers = "w542dp-h700dp-night-xhdpi")
    fun wideDarkLoaded() = loadedPicture("new-wide-dark-100", dark = true, textScale = 1f, rtl = false, embedded = true)

    @Test
    @Config(qualifiers = "w542dp-h700dp-xhdpi")
    fun wideLightTwoHundred() = loadedPicture("new-wide-light-200", dark = false, textScale = 2f, rtl = false, embedded = true)

    /** The loading state keeps its words while the notices are still unread. */
    @Test
    fun loadingState() {
        val gate = CompletableDeferred<String>()
        show(dark = false, textScale = 1f, rtl = false, embedded = false, readNotices = { gate.await() })
        capture("new-loading-light-100")
    }

    /** The failure state says the notices could not be read. */
    @Test
    fun failureState() {
        show(dark = false, textScale = 1f, rtl = false, embedded = false, readNotices = { throw IOException("invented failure") }, waitText = LICENSES_FAILED_TEXT)
        capture("new-failure-light-100")
    }

    /** The failure state in dark. */
    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun darkFailureState() {
        show(dark = true, textScale = 1f, rtl = false, embedded = false, readNotices = { throw IOException("invented failure") }, waitText = LICENSES_FAILED_TEXT)
        capture("new-failure-dark-100")
    }

    @Test
    fun openingTimeWithSmallNotices() {
        var mounted by mutableStateOf(false)
        var generation by mutableStateOf(0)
        composeTestRule.setContent {
            playerTheme {
                if (mounted) {
                    key(generation) {
                        Box(modifier = Modifier.fillMaxSize()) {
                            licensesRoute(
                                readNotices = { PICTURE_NOTICES },
                                onBack = { },
                                modifier = Modifier.fillMaxSize(),
                                fold = flatCrease(),
                            )
                        }
                    }
                }
            }
        }
        val times = mutableListOf<Long>()
        repeat(3) {
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
            val started = System.nanoTime()
            composeTestRule.runOnIdle {
                generation += 1
                mounted = true
            }
            composeTestRule.waitUntil(timeoutMillis = 60_000) {
                composeTestRule.onAllNodesWithText("Android libraries (2 artifacts)", substring = true).fetchSemanticsNodes().isNotEmpty()
            }
            times.add((System.nanoTime() - started) / 1_000_000)
        }
        shotsFolder()?.let { folder ->
            File(folder, "new-open-small-timing.txt").writeText("new page open ms with ${PICTURE_NOTICES.length} chars: $times\n")
        }
    }

    @Test
    fun openingTimeWithPreloadedBlocks() {
        val blocks = licenseNoticeBlocks(BIG_NOTICES)
        var mounted by mutableStateOf(false)
        var generation by mutableStateOf(0)
        composeTestRule.setContent {
            playerTheme {
                if (mounted) {
                    key(generation) {
                        val page = remember {
                            LicensesPageState().apply {
                                embedded.value = false
                                backSpokenName.value = "Back"
                                header.embeddedStartInset.value = 16f
                                textInset.value = 16f
                                showsAboutSlint.value = false
                                this.blocks.value = blocks
                                loadingText.value = ""
                                failureText.value = ""
                                back.f = { }
                            }
                        }
                        Box(modifier = Modifier.fillMaxSize()) {
                            generatedScreenHost(fold = flatCrease()) {
                                LicensesPage(page, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
            }
        }
        val times = mutableListOf<Long>()
        repeat(3) {
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
            val started = System.nanoTime()
            composeTestRule.runOnIdle {
                generation += 1
                mounted = true
            }
            composeTestRule.waitUntil(timeoutMillis = 60_000) {
                composeTestRule.onAllNodesWithText("First entry", substring = true).fetchSemanticsNodes().isNotEmpty()
            }
            times.add((System.nanoTime() - started) / 1_000_000)
        }
        val textNodes = composeTestRule.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Text), useUnmergedTree = true).fetchSemanticsNodes().size
        shotsFolder()?.let { folder ->
            File(folder, "new-preloaded-timing.txt").writeText("new preloaded page open ms with ${BIG_NOTICES.length} chars and ${blocks.size} blocks, text nodes=$textNodes: $times\n")
        }
    }

    /** Measures the shared splitter and page-record mapping time five times on the long notice text. */
    @Test
    fun splitTimeWithLongNotices() {
        val times = mutableListOf<Long>()
        var count = 0
        repeat(5) {
            val started = System.nanoTime()
            val blocks = licenseNoticeBlocks(BIG_NOTICES)
            count = blocks.size
            times.add((System.nanoTime() - started) / 1_000_000)
        }
        shotsFolder()?.let { folder ->
            File(folder, "new-split-timing.txt").writeText("new split+map ms for ${BIG_NOTICES.length} chars and $count blocks: $times\n")
        }
    }

    /** Measures the generated page's opening time three times with the same long notice text. */
    @Test
    fun openingTimeWithLongNotices() {
        var mounted by mutableStateOf(false)
        var generation by mutableStateOf(0)
        composeTestRule.setContent {
            playerTheme {
                if (mounted) {
                    key(generation) {
                        Box(modifier = Modifier.fillMaxSize()) {
                            licensesRoute(
                                readNotices = { BIG_NOTICES },
                                onBack = { },
                                modifier = Modifier.fillMaxSize(),
                                fold = flatCrease(),
                            )
                        }
                    }
                }
            }
        }
        val times = mutableListOf<Long>()
        repeat(3) {
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
            val started = System.nanoTime()
            composeTestRule.runOnIdle {
                generation += 1
                mounted = true
            }
            composeTestRule.waitUntil(timeoutMillis = 60_000) {
                composeTestRule.onAllNodesWithText("First entry", substring = true).fetchSemanticsNodes().isNotEmpty()
            }
            times.add((System.nanoTime() - started) / 1_000_000)
        }
        shotsFolder()?.let { folder ->
            File(folder, "new-open-timing.txt").writeText("new page open ms with ${BIG_NOTICES.length} chars: $times\n")
        }
    }
}
