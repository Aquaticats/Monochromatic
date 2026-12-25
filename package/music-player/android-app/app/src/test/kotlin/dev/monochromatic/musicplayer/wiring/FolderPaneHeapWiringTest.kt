//! What the open folder pane holds on the heap for each folder, and how many names it composes, at the folders of a
//! million songs under one letter
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.NAMES_LAID_OUT_AT_ONCE
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.liveHeapBytes
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** A million songs at 120 to a folder. */
private const val MANY_FOLDERS: Int = 8_400

/** Folders of the smaller library, whose pane holds all that does not grow with the folders. */
private const val FEW_FOLDERS: Int = 1_000

/**
 * Most bytes a folder may add to what the open pane holds.
 *
 * At 8,400 folders this allows under 9 MB, of the 256 MB a phone gives the app.
 */
private const val BYTES_A_FOLDER: Long = 1_024

/** Most names that may stand composed in the pane of this test: what fits into three panes of 48 dp targets. */
private const val COMPOSED_AT_MOST: Int = (640 / 48) * (360 / 48) * 3

/** How long the layout of a library may take. */
private const val HEAP_LAYOUT_WAIT_MS: Long = 120_000

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPaneHeapWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Library the pane shows; none shows the empty pane. */
    private val given = mutableStateOf<List<RailSection>>(emptyList())

    /** Opens the pane on [sections] of [count] folders, and returns how many names stand composed. */
    private fun open(sections: List<RailSection>, count: Int): Int {
        ShadowLog.clear()
        composeTestRule.runOnUiThread { given.value = sections }
        val names = hasText("folder", substring = true)
        try {
            composeTestRule.waitUntil(timeoutMillis = 30_000) {
                (count <= NAMES_LAID_OUT_AT_ONCE || wholeRowsLaidOut()) &&
                    composeTestRule.onAllNodes(names, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
            }
        } catch (failed: Throwable) {
            val logged: List<String> = ShadowLog.getLogsForTag("MusicPlayerFolderPane").map { line -> line.msg }
            val seen: Int = composeTestRule.onAllNodes(names, useUnmergedTree = true).fetchSemanticsNodes().size
            println("folder pane: gave up at $count folders, $seen names seen, logged $logged")
            throw failed
        }
        composeTestRule.waitForIdle()
        // Each target draws its name twice, one unseen to size it; the merged tree counts targets.
        return composeTestRule.onAllNodes(names).fetchSemanticsNodes().size
    }

    @Test
    fun aFolderCostsAnOpenPaneLittle() {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(360.dp, 640.dp)) {
                    folderPickerPane(sections = given.value, currentFolder = null, onSelectFolder = { })
                }
            }
        }
        // Both libraries are made before the first count, so their names weigh in both counts alike.
        val few: List<RailSection> = railFor(List(FEW_FOLDERS) { at -> "A folder %05d".format(at) })
        val many: List<RailSection> = railFor(List(MANY_FOLDERS) { at -> "A folder %05d".format(at) })
        open(few, FEW_FOLDERS)
        val heldWithFew: Long = liveHeapBytes()
        val composed: Int = open(many, MANY_FOLDERS)
        val heldWithMany: Long = liveHeapBytes()
        val aFolder: Long = (heldWithMany - heldWithFew) / (MANY_FOLDERS - FEW_FOLDERS)
        println("folder pane: $aFolder bytes a folder, $composed names composed at $MANY_FOLDERS folders")
        assertTrue("$aFolder bytes a folder, over $BYTES_A_FOLDER", aFolder <= BYTES_A_FOLDER)
        assertTrue("$composed names composed, over $COMPOSED_AT_MOST", composed in 1..COMPOSED_AT_MOST)
    }
}
