// The unfolded pane headers keep Android's 56 dp top bar at 100 and 200 percent text in the generated window.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.unit.Density
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Wide window where the two unfolded pane headers stand at one physical pixel per dp. */
private const val WIDE_QUALIFIERS: String = "w900dp-h800dp-mdpi"

/** Slack in dp for an edge rounded to a whole pixel. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Android's top bar height in dp, below the system bars. */
private const val TOP_BAR_MIN_HEIGHT_DP: Float = 56f

/** Template the track rows read, which shows each file's extension. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** Invented folder name of the library, shown in the unfolded folders header. */
private const val FOLDER_NAME: String = "Music"

/** Renders the real player host in the generated window and measures the unfolded pane headers. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = WIDE_QUALIFIERS)
class HeaderMaterialGeometryWiringTest {
    /** Compose rule that hosts each case's content. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a fake engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Saves the track-row template and opens one invented folder. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved template. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        controller.openLibrary(
            listOf(Track(uri = "content://invented/tree/alpha/document/0", displayPath = "$FOLDER_NAME/${titleOf(0)}.mp3")),
        )
    }

    /** Renders the window at each of [scales] and returns each unfolded header's height in dp. */
    private fun headerHeightsAt(scales: List<Float>, tag: String): List<Float> {
        /** Text scale applied to the composition, changed between reads. */
        var textScale by mutableStateOf(scales.first())
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = textScale)) {
                MaterialTheme {
                    Box(modifier = Modifier.fillMaxSize()) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                            libraryName = FOLDER_NAME,
                        )
                    }
                }
            }
        }
        /** Header heights in dp, one for each requested text scale. */
        val heights = mutableListOf<Float>()
        for (scale in scales) {
            composeTestRule.runOnIdle { textScale = scale }
            composeTestRule.waitForIdle()
            /** The placed header node under its written Slint id. */
            val node = composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
                .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }
            heights.add(composeTestRule.runOnIdle { node.boundsInRoot.height / composeTestRule.density.density })
        }
        return heights
    }

    /** The unfolded left pane header keeps Android's 56 dp top bar at 100 and 200 percent text. */
    @Test
    fun theUnfoldedFoldersHeaderKeepsItsTopBarHeight() {
        /** Requested text scales. */
        val scales = listOf(1f, 2f)
        /** Header heights at those scales. */
        val heights = headerHeightsAt(scales = scales, tag = "unfolded-folders-header")
        for (index in scales.indices) {
            assertEquals(
                "the unfolded folders header is ${heights[index]} dp tall at text scale ${scales[index]}",
                TOP_BAR_MIN_HEIGHT_DP,
                heights[index],
                EDGE_SLACK_DP,
            )
        }
    }

    /** The unfolded right pane header keeps Android's 56 dp top bar at 100 and 200 percent text. */
    @Test
    fun theUnfoldedTrackHeaderKeepsItsTopBarHeight() {
        /** Requested text scales. */
        val scales = listOf(1f, 2f)
        /** Header heights at those scales. */
        val heights = headerHeightsAt(scales = scales, tag = "unfolded-track-header")
        for (index in scales.indices) {
            assertEquals(
                "the unfolded track header is ${heights[index]} dp tall at text scale ${scales[index]}",
                TOP_BAR_MIN_HEIGHT_DP,
                heights[index],
                EDGE_SLACK_DP,
            )
        }
    }
}
