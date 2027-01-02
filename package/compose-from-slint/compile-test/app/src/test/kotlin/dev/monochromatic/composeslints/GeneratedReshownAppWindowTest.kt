// The generated player window must bring its header buttons back to the screen, to TalkBack and to a press after
// Search opens and the player route returns.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import dev.monochromatic.composeslints.player.AppWindow
import dev.monochromatic.composeslints.player.AppWindowState
import dev.monochromatic.composeslints.player.FolderNamesApp
import dev.monochromatic.composeslints.player.FolderNamesState
import dev.monochromatic.composeslints.player.TrackListPaneApp
import dev.monochromatic.composeslints.player.TrackListPaneState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
import org.junit.Assert.assertEquals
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
        var searches = 0
        state.openSearch.f = { searches += 1 }
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(Modifier.requiredSize(411.dp, 891.dp)) {
                        AppWindow(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists()
        rule.onNodeWithContentDescription("Search music").assertExists()
        rule.runOnIdle { state.route.set(1) }
        rule.waitForIdle()
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertDoesNotExist()
        rule.runOnIdle { state.route.set(0) }
        rule.waitForIdle()
        rule.onNodeWithTag("header-actions", useUnmergedTree = true).assertExists()
        rule.onNodeWithContentDescription("Search music").assertExists()
        rule.onNodeWithContentDescription("Settings").assertExists()
        rule.onNodeWithContentDescription("Search music").performClick()
        rule.waitForIdle()
        assertEquals("searches after the buttons came back", 1, searches)
    }
}
