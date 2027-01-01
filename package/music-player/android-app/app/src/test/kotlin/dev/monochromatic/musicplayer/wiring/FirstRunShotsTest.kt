// Temporary capture and timing of the first-run pane while the hand-written drawing and the generated
// FirstRunPane both exist: each case draws the old pane and the new pane in turn, and one case times
// the opening of both arms in alternating turns. Writes into the folder named by MUSIC_PLAYER_FIRST_RUN_SHOTS.
// This file is removed again before the change lands.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Rect as AndroidRect
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LOADING_NOTICE_DELAY_MS
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.firstRunHandWrittenForPictures
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.spokenMessage
import dev.monochromatic.musicplayer.trackListMessage
import java.io.File
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Writes old and new pictures of the first-run pane and times the opening of both. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class FirstRunShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())

    /** Whether the host subtree is mounted. */
    private var mounted by mutableStateOf(false)

    /** Mount generation, bumped for every arm so the host subtree is built from scratch. */
    private var generation by mutableStateOf(0)

    /** Fold reports the fake platform tracker sends. */
    private val foldReports = MutableStateFlow(WindowLayoutInfo(emptyList()))

    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    @After
    fun restoreFoldTracker() {
        WindowInfoTracker.reset()
    }

    private fun shotsFolder(): File? = System.getenv("MUSIC_PLAYER_FIRST_RUN_SHOTS")?.let { folder ->
        File(folder).apply { mkdirs() }
    }

    /** Replaces the platform fold tracker with one that reports [fold] every time it is asked. */
    private fun reportFold(fold: FoldingFeature) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = foldReports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = foldReports
            }
        })
        foldReports.value = WindowLayoutInfo(listOf(fold))
    }

    /** A horizontal separating fold across the message, in root pixels of the cover window. */
    private fun lyingFold(): FoldingFeature {
        val density = PIXELS_PER_DP
        val top = (140f * density).toInt()
        val bottom = (152f * density).toInt()
        return object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, top, 5000, bottom)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
    }

    /** Captures the current composition as a PNG file named [name]. */
    private fun capture(name: String) {
        val folder = shotsFolder() ?: return
        File(folder, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Mounts the real player host with [message] and waits for its first frame. */
    private fun mountHost(message: TrackListMessage?, scale: Float, direction: LayoutDirection) {
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, scale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    if (mounted) {
                        key(generation) {
                            playerHost(
                                controller = controller,
                                feedback = FeedbackHostState(),
                                onChooseFolder = {},
                                firstRunMessage = message,
                                libraryName = libraryDisplayName(null),
                                folderOpen = false,
                            )
                        }
                    }
                }
            }
        }
    }

    /** Draws the old pane and the new pane of the same case and writes both pictures. */
    private fun shootPair(
        name: String,
        scale: Float = 1f,
        direction: LayoutDirection = LayoutDirection.Ltr,
        fold: Boolean = false,
    ) {
        assumeTrue(System.getenv("MUSIC_PLAYER_FIRST_RUN_SHOTS") != null)
        val shown: TrackListMessage = trackListMessage(
            state = FirstRunState.DECLINED,
            folderName = null,
            onAllowAccess = {},
            onOpenFolder = {},
        )
        if (fold) {
            reportFold(lyingFold())
        }
        mountHost(message = shown, scale = scale, direction = direction)
        for (old in listOf(true, false)) {
            composeTestRule.runOnIdle {
                firstRunHandWrittenForPictures = old
                generation += 1
                mounted = true
            }
            if (fold) {
                foldReports.value = WindowLayoutInfo(listOf(lyingFold()))
            }
            composeTestRule.waitForIdle()
            capture("${if (old) "old" else "new"}-$name")
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
        }
    }

    /** Draws the loading notice of the old and the new pane, after the library read outlasts the notice delay. */
    private fun shootLoadingPair() {
        assumeTrue(System.getenv("MUSIC_PLAYER_FIRST_RUN_SHOTS") != null)
        composeTestRule.mainClock.autoAdvance = false
        firstRunHandWrittenForPictures = true
        mounted = true
        generation = 1
        mountHost(message = null, scale = 1f, direction = LayoutDirection.Ltr)
        for (old in listOf(true, false)) {
            if (!old) {
                composeTestRule.runOnIdle {
                    firstRunHandWrittenForPictures = false
                    generation += 1
                }
            }
            composeTestRule.mainClock.advanceTimeByFrame()
            composeTestRule.mainClock.advanceTimeBy(LOADING_NOTICE_DELAY_MS * 2L)
            composeTestRule.mainClock.advanceTimeByFrame()
            composeTestRule.waitForIdle()
            capture("${if (old) "old" else "new"}-loading-100")
        }
    }

    @Test
    fun light100() = shootPair("light-100")

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark100() = shootPair("dark-100")

    @Test
    fun light200() = shootPair("light-200", scale = 2f)

    @Test
    @Config(qualifiers = COVER_DARK)
    fun dark200() = shootPair("dark-200", scale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xxhdpi")
    fun narrow100() = shootPair("narrow-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-xxhdpi")
    fun wide100() = shootPair("wide-100")

    @Test
    fun rtl100() = shootPair("rtl-100", direction = LayoutDirection.Rtl)

    @Test
    fun lyingFold100() = shootPair("lying-fold-100", fold = true)

    @Test
    fun loading100() = shootLoadingPair()

    /** Compares the median opening time of the old hand-written pane and the generated pane in alternating turns. */
    @Test
    fun openingTimeOldAndNewInTurns() {
        val folder: String? = System.getenv("MUSIC_PLAYER_FIRST_RUN_SHOTS")
        assumeTrue(folder != null)
        val shown: TrackListMessage = trackListMessage(
            state = FirstRunState.DECLINED,
            folderName = null,
            onAllowAccess = {},
            onOpenFolder = {},
        )
        val spoken: String = spokenMessage(shown.copy)
        mountHost(message = shown, scale = 1f, direction = LayoutDirection.Ltr)
        composeTestRule.waitForIdle()
        /** Times one remount of the host until the message reaches the semantics tree. */
        fun measure(old: Boolean): Long {
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
            val started = System.nanoTime()
            composeTestRule.runOnIdle {
                firstRunHandWrittenForPictures = old
                generation += 1
                mounted = true
            }
            composeTestRule.waitUntil(timeoutMillis = 60_000) {
                composeTestRule.onAllNodesWithContentDescription(spoken).fetchSemanticsNodes().isNotEmpty()
            }
            return (System.nanoTime() - started) / 1_000_000
        }
        // Warm both arms once before timing.
        measure(old = true)
        measure(old = false)
        val oldTimes = mutableListOf<Long>()
        val newTimes = mutableListOf<Long>()
        val rounds = 8
        for (round in 0 until rounds) {
            val order: List<Boolean> = if (round % 2 == 0) listOf(true, false) else listOf(false, true)
            for (old in order) {
                val value: Long = measure(old = old)
                if (old) oldTimes += value else newTimes += value
            }
        }
        fun median(values: List<Long>): Double {
            val sorted = values.sorted()
            val middle = sorted.size / 2
            return if (sorted.size % 2 == 0) (sorted[middle - 1] + sorted[middle]) / 2.0 else sorted[middle].toDouble()
        }
        val lines: List<String> = listOf(
            "old ms: $oldTimes",
            "new ms: $newTimes",
            "old median ${median(oldTimes)} ms, range ${oldTimes.min()}..${oldTimes.max()}",
            "new median ${median(newTimes)} ms, range ${newTimes.min()}..${newTimes.max()}",
            "ratio old/new median ${median(oldTimes) / median(newTimes)}",
        )
        File(folder!!, "first-run-opening.txt").writeText(lines.joinToString("\n") + "\n")
        println("FIRST-RUN-OPENING " + lines.joinToString(" | "))
    }
}
