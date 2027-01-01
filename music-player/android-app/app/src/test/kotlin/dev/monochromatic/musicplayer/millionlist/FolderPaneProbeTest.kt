// Measures the folder pane over invented libraries: what an open pane holds on the heap, how long opening it takes,
// how long a jump of the letter rail takes, and how many names stand composed.
// Skipped unless MUSIC_PLAYER_FOLDER_PANE_PROBE names the file the results are appended to.
// Times are of Robolectric on a JVM: they compare the pane with itself and are not a phone's.
package dev.monochromatic.musicplayer.millionlist

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.liveHeapBytes
import dev.monochromatic.musicplayer.wiring.wholeRowsLaidOut
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** Folder counts measured; the last is a million songs at 120 to a folder. */
private val COUNTS: List<Int> = listOf(100, 1_000, 8_400)

/** Times each case is measured. */
private const val ROUNDS: Int = 3

/** How long one opening may take before the probe gives up. */
private const val WAIT_MS: Long = 300_000

/** Far enough to scroll any of these lists to its end. */
private const val TO_THE_END_PX: Float = 10_000_000f

/** Nanoseconds in a millisecond. */
private const val NANOS_A_MS: Long = 1_000_000

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPaneProbeTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Library the pane shows; none shows the empty pane, which holds nothing of a library. */
    private val given = mutableStateOf<List<RailSection>>(emptyList())

    private fun show(sections: List<RailSection>) {
        composeTestRule.runOnUiThread { given.value = sections }
    }

    private fun composedNames(): Int =
        composeTestRule.onAllNodes(hasText("folder", substring = true), useUnmergedTree = false).fetchSemanticsNodes().size

    private fun timedMs(block: () -> Unit): Long {
        val began: Long = System.nanoTime()
        block()
        return (System.nanoTime() - began) / NANOS_A_MS
    }

    /** Opens the pane on [count] folders, jumps to its last letter, and returns one line of figures. */
    private fun measure(count: Int, spread: Boolean, round: Int): String {
        val names: List<String> = List(count) { at ->
            val letter: Char = if (spread) 'A' + at % ('Z' - 'A' + 1) else 'A'
            "$letter folder %05d round $round".format(at)
        }
        val sections: List<RailSection> = railFor(names)
        // A library of one folder takes the place of the last one laid out, then no library at all.
        show(railFor(listOf("z")))
        composeTestRule.waitForIdle()
        show(emptyList())
        composeTestRule.waitForIdle()
        ShadowLog.clear()
        var firstNamesMs = 0L
        val openMs: Long = timedMs {
            show(sections)
            val began: Long = System.nanoTime()
            composeTestRule.waitUntil(WAIT_MS) { composedNames() > 0 }
            firstNamesMs = (System.nanoTime() - began) / NANOS_A_MS
            composeTestRule.waitUntil(WAIT_MS) { names.size <= 256 || wholeRowsLaidOut() }
            composeTestRule.waitForIdle()
        }
        val composed: Int = composedNames()
        // Away from the top first, so that the jump has somewhere to go.
        composeTestRule.onNode(hasScrollToIndexAction())
            .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, TO_THE_END_PX) }
        composeTestRule.waitForIdle()
        val letter: String = if (spread) "Z" else "A"
        val cell = composeTestRule.onNode(hasText(letter) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Selected))
        cell.performScrollTo()
        composeTestRule.waitForIdle()
        val jumpMs: Long = timedMs {
            cell.performClick()
            composeTestRule.waitForIdle()
        }
        return "folders=$count letters=${if (spread) "all" else "one"} round=$round composed=$composed firstNamesMs=$firstNamesMs openMs=$openMs jumpMs=$jumpMs"
    }

    /** The results file, or the case is skipped; and the pane, empty. */
    private fun startPane(): File {
        val results: String? = System.getenv("MUSIC_PLAYER_FOLDER_PANE_PROBE")
        assumeTrue(results != null)
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(360.dp, 640.dp)) {
                    folderPickerPane(sections = given.value, currentFolder = null, onSelectFolder = { })
                }
            }
        }
        return File(results!!)
    }

    /**
     * What an open pane holds over a pane of one folder.
     *
     * Each size has a case of its own: a composition that has shown a large library before keeps some of it until
     * another is composed, which would be taken off the next count.
     */
    private fun measureHeap(count: Int, spread: Boolean) {
        val out: File = startPane()
        val names: List<String> = List(count) { at ->
            val letter: Char = if (spread) 'A' + at % ('Z' - 'A' + 1) else 'A'
            "$letter folder %05d".format(at)
        }
        val sections: List<RailSection> = railFor(names)
        show(railFor(listOf("z")))
        composeTestRule.waitForIdle()
        ShadowLog.clear()
        val before: Long = liveHeapBytes()
        show(sections)
        composeTestRule.waitUntil(WAIT_MS) { composedNames() > 0 && (count <= 256 || wholeRowsLaidOut()) }
        composeTestRule.waitForIdle()
        ShadowLog.clear()
        val held: Long = liveHeapBytes() - before
        out.appendText(
            "heap folders=$count letters=${if (spread) "all" else "one"} held=$held heldAFolder=${held / count} " +
                "composed=${composedNames()}\n",
        )
    }

    @Test
    fun heapOfAHundredUnderOneLetter() = measureHeap(count = 100, spread = false)

    @Test
    fun heapOfAHundredSpread() = measureHeap(count = 100, spread = true)

    @Test
    fun heapOfAThousandUnderOneLetter() = measureHeap(count = 1_000, spread = false)

    @Test
    fun heapOfAThousandSpread() = measureHeap(count = 1_000, spread = true)

    @Test
    fun heapOfAMillionSongsUnderOneLetter() = measureHeap(count = 8_400, spread = false)

    @Test
    fun heapOfAMillionSongsSpread() = measureHeap(count = 8_400, spread = true)

    @Test
    fun probe() {
        val out: File = startPane()
        // Once unrecorded, so that classes and fonts are loaded.
        measure(count = 1_000, spread = true, round = 0)
        for (round in 1..ROUNDS) {
            for (count in COUNTS) {
                for (spread in listOf(false, true)) {
                    out.appendText(measure(count = count, spread = spread, round = round) + "\n")
                }
            }
        }
    }
}
