package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.activity.ComponentActivity
import android.view.ViewConfiguration
import dev.monochromatic.musicplayer.CompositionTestHook
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.generated.support.SlintMeasurement
import dev.monochromatic.musicplayer.playerHost
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Folders of the invented library, one for each letter the strip shows. */
private val ACTION_FOLDERS: List<String> = listOf("Amber Umbrella", "Birch Tide", "Copper Snowfall", "Dune River", "Ember Quiet Street")

/** Invented songs in each folder. */
private const val ACTION_SONGS_IN_A_FOLDER: Int = 100

/** Size of the test window lying on its side, as on a tablet. */
private val LYING_WINDOW: DpSize = DpSize(width = 1_280.dp, height = 800.dp)

/** Size of the same window standing upright. */
private val UPRIGHT_WINDOW: DpSize = DpSize(width = 800.dp, height = 1_280.dp)

/** Most names printed of each kind of count. */
private const val NAMES_PRINTED: Int = 14

/** Most characters printed of a text. */
private const val WORDS_PRINTED: Int = 24

/** Nanoseconds in a millisecond. */
private const val NANOSECONDS_IN_A_MILLISECOND: Long = 1_000_000L

/**
 * Counts what one action of a listener makes the whole window compose, measure and wake.
 *
 * On a tablet each of these actions built the window several times over, and no test counted them: only scrolling was.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1280dp-h1280dp-xhdpi")
class WholeWindowActionCountsWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val controller = PlayerController(ReportingAudioEngine())

    /** Size of the window now. */
    private var windowSize: DpSize by mutableStateOf(LYING_WINDOW)

    @Before
    fun resetProcessState() {
        SweepProgress.reset()
    }

    @After
    fun finish() {
        controller.searchHost?.close()
        controller.searchHost = null
        CompositionTestHook.stop()
        SlintMeasurement.stop()
    }

    /** Shows the host with the invented library. */
    private fun showHost() {
        controller.openLibrary(
            ACTION_FOLDERS.flatMap { folder ->
                (0 until ACTION_SONGS_IN_A_FOLDER).map { number ->
                    Track(uri = "content://invented/action/$folder/$number", displayPath = "$folder/${titleOf(number)}.mp3")
                }
            },
        )
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(windowSize)) {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Runs [action] with every counter on, prints its counts and returns them. */
    private fun measure(
        label: String,
        action: () -> Unit,
    ): Map<String, Long> {
        CompositionTestHook.reset()
        SlintMeasurement.reset()
        val began = System.nanoTime()
        action()
        composeTestRule.waitForIdle()
        val took = (System.nanoTime() - began) / NANOSECONDS_IN_A_MILLISECOND
        CompositionTestHook.stop()
        SlintMeasurement.stop()
        val generated = SlintMeasurement.compositionCounts()
        println(
            "ACTION $label: $took ms, late writes ${SlintMeasurement.lateWrites}, components composed ${generated.values.sum()}, " +
                "layouts measured ${SlintMeasurement.layoutsMeasured}, sizes read again ${SlintMeasurement.sizesReadAgain}, " +
                "measured again ${SlintMeasurement.measuredAgain}, states made ${SlintMeasurement.mutableStates}, " +
                "states read ${SlintMeasurement.stateReads}, texts laid out ${SlintMeasurement.textLayouts().size}",
        )
        println("ACTION $label generated: " + generated.entries.sortedByDescending { it.value }.take(NAMES_PRINTED).joinToString { "${it.key} ${it.value}" })
        println("ACTION $label app: " + CompositionTestHook.snapshot().entries.sortedByDescending { it.value }.take(NAMES_PRINTED).joinToString { "${it.key} ${it.value}" })
        println("ACTION $label texts: " + SlintMeasurement.textLayouts().groupingBy { "${it.origin} '${it.text.take(WORDS_PRINTED)}'" }.eachCount().entries.sortedByDescending { it.value }.take(NAMES_PRINTED).joinToString { "${it.key} ${it.value}" })
        println("ACTION $label late writes: " + SlintMeasurement.lateWritesByPlace().entries.sortedByDescending { it.value }.take(NAMES_PRINTED).joinToString { "${it.key} ${it.value}" })
        return generated
    }

    /** Presses whatever says [name]. */
    private fun press(name: String) {
        composeTestRule.onAllNodes((hasContentDescription(name, substring = true) or hasText(name, substring = true)) and hasClickAction())
            .onFirst().performClick()
    }

    /** Goes back as the system's button does. */
    private fun goBack() {
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
    }

    /** A letter typed into Search composes each text part shown, of each row the matches fill, at most once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLetterTypedIntoSearchComposesEachShownMatchPartAtMostOnce() {
        controller.searchHost = SearchHost()
        showHost()
        // Finish indexing the invented library before the measured letter, as a listener opens Search after the scan.
        controller.searchHost?.ask("")
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.runOnIdle { controller.searchHost?.shownAnswer?.complete == true }
        }
        press("Search music")
        composeTestRule.waitForIdle()
        /** The query field of the open Search page. */
        val field = composeTestRule.onNode(hasSetTextAction() and hasContentDescription("Search music", substring = true))
        field.performTextInput("t")
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.runOnIdle {
                controller.searchHost?.shownAnswer?.let { answer -> answer.query == "t" && answer.complete } == true
            }
        }
        composeTestRule.waitForIdle()
        /** Counts of the letter typed on the rows the letter before already showed. */
        val composed = measure("letter typed into Search") {
            field.performTextInput("r")
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                composeTestRule.runOnIdle {
                    controller.searchHost?.shownAnswer?.let { answer -> answer.query == "tr" && answer.complete } == true
                }
            }
        }
        /** Bounds of the result list on the screen. */
        val listBounds = composeTestRule.onNodeWithTag("results", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        /** Tags of the text pieces a result line draws. */
        val pieceTags = listOf("title-text", "title-second-text", "parent-text", "parent-second-text")
        /** Text pieces of result rows that stand in the list viewport now. */
        val shownParts = pieceTags.sumOf { tag ->
            composeTestRule.onAllNodes(
                hasTestTag(tag) and hasAnyAncestor(hasTestTag("results")),
                useUnmergedTree = true,
            ).fetchSemanticsNodes().count { node ->
                node.layoutInfo.isPlaced && node.boundsInRoot.top < listBounds.bottom && node.boundsInRoot.bottom > listBounds.top
            }
        }
        /** Text parts composed by the letter. */
        val composedTexts = composed["Text"] ?: 0L
        assertTrue(
            "a letter typed composed $composedTexts text parts for $shownParts parts shown",
            composedTexts <= shownParts.toLong(),
        )
    }

    /** Each action of a listener, one after the other. */
    @Test(timeout = CASE_LIMIT_MS)
    fun countsOfEachActionOfAListener() {
        showHost()
        measure("nothing") { }
        measure("folder chosen") { press("Birch Tide") }
        measure("folder chosen again") { press("Amber Umbrella") }
        measure("Settings opened") { press("Settings") }
        measure("Settings left") { goBack() }
        measure("Settings opened again") { press("Settings") }
        measure("Settings left again") { goBack() }
        measure("song menu opened") {
            val row = composeTestRule.onNode(rowNamed(titleOf(0)), useUnmergedTree = true)
            row.performTouchInput { down(center) }
            composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
            composeTestRule.waitForIdle()
            row.performTouchInput { up() }
        }
        measure("song menu left") { goBack() }
        measure("turned upright") { windowSize = UPRIGHT_WINDOW }
        measure("turned back") { windowSize = LYING_WINDOW }
    }
}
