// Temporary probe: draws the generated player window and hides and shows the header actions by changing route.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import dev.monochromatic.composeslints.player.AppWindow
import dev.monochromatic.composeslints.player.AppWindowState
import dev.monochromatic.composeslints.player.FolderNamesApp
import dev.monochromatic.composeslints.player.FolderNamesState
import dev.monochromatic.composeslints.player.TrackListPaneApp
import dev.monochromatic.composeslints.player.TrackListPaneState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedReshownAppWindowTest {
    @get:Rule
    val rule = createComposeRule()

    private val emptyTrackListPaneApp: TrackListPaneApp = object : TrackListPaneApp {
        @Composable
        override fun TrackListPane(
            state: TrackListPaneState,
            modifier: Modifier,
        ) {
            Box(modifier)
        }
    }

    private val emptyFolderNamesApp: FolderNamesApp = object : FolderNamesApp {
        @Composable
        override fun FolderNames(
            state: FolderNamesState,
            modifier: Modifier,
        ) {
            Box(modifier)
        }

        override fun requestScroll(state: FolderNamesState, key: String) = Unit

        override fun revealCurrent(state: FolderNamesState) = Unit

        override fun revealRing(state: FolderNamesState): Unit = Unit

        override fun focusList(state: FolderNamesState) = Unit
    }

    @Test
    fun headerActionsComeBackWhenRouteReturnsToPlayer() {
        val state = AppWindowState(folderNamesApp = emptyFolderNamesApp, trackListPaneApp = emptyTrackListPaneApp)
        state.libraryAvailable.set(true)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    println("TESTCOMP route=${state.route.value}")
                    Box(Modifier.requiredSize(411.dp, 891.dp)) {
                        AppWindow(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists()
        println("PROBE before route=${state.route.value} visible=${state.headerActions.visible.value} w=${state.headerActions.assignedWidth} h=${state.headerActions.assignedHeight} headerH=${state.foldedHeader.height.value}")
        rule.runOnIdle { state.route.set(1) }
        rule.waitForIdle()
        println("PROBE hidden route=${state.route.value} visible=${state.headerActions.visible.value} w=${state.headerActions.assignedWidth} h=${state.headerActions.assignedHeight} headerH=${state.foldedHeader.height.value}")
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertDoesNotExist()
        rule.runOnIdle { state.route.set(0) }
        rule.waitForIdle()
        println("PROBE back route=${state.route.value} visible=${state.headerActions.visible.value} w=${state.headerActions.assignedWidth} h=${state.headerActions.assignedHeight} headerH=${state.foldedHeader.height.value}")
        runCatching { rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists() }
            .onFailure { println("PROBE tag still missing after route back") }
        runCatching { rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists() }
        rule.runOnIdle { state.route.set(1) }
        rule.waitForIdle()
        rule.runOnIdle { state.route.set(0) }
        rule.waitForIdle()
        println("PROBE second cycle visible=${state.headerActions.visible.value}")
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists()
    }
}
