package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose rule and test-tag finders.
// Why: the test draws each generated screen and finds its written elements by the ids from the `.slint` files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, onAllNodesWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag

// What: `dev.monochromatic.composeslints.screens.*` imports the generated examples and their state classes.
// Why: each case draws the exact Kotlin the generator wrote for a small `.slint` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PathSample, PathSampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FlickablePane
import dev.monochromatic.composeslints.screens.FlickablePaneState
import dev.monochromatic.composeslints.screens.ListViewExample
import dev.monochromatic.composeslints.screens.ListViewExampleState
import dev.monochromatic.composeslints.screens.PathSample
import dev.monochromatic.composeslints.screens.PathSampleState
import dev.monochromatic.composeslints.screens.ScrollViewPane
import dev.monochromatic.composeslints.screens.ScrollViewPaneState
import dev.monochromatic.composeslints.screens.WrittenIds
import dev.monochromatic.composeslints.screens.WrittenIdsState

// What: `org.junit.*` brings the rule field and the test annotations.
// Why: each drawn check runs on Robolectric's Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test } from 'test';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedWrittenIdsTest` checks that drawn elements answer to the ids written in their `.slint` files.
// Why: the conformance bench and the app's tests find every named element by that id.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('written ids', () => { it('tags each drawn element', () => {}); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedWrittenIdsTest {
    // What: `composeTestRule` hosts one generated screen in an empty activity.
    // Why: the Compose rule draws it and exposes the semantics tree with test tags.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `pathElementsCarryTheirWrittenIds` draws PathSample and finds both paths by their ids.
    // Why: the marked glyph is named `mark` and the decorative outline is named `outline` in PathSample.
    @Test
    fun pathElementsCarryTheirWrittenIds() {
        composeTestRule.setContent {
            PathSample(PathSampleState())
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("mark", useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag("outline", useUnmergedTree = true).assertExists()
    }

    // What: `flickableCarriesItsWrittenId` draws FlickablePane and finds its Flickable by `flick`.
    // Why: `flick` is the id written on the Flickable element in the example.
    @Test
    fun flickableCarriesItsWrittenId() {
        composeTestRule.setContent {
            FlickablePane(FlickablePaneState())
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("flick", useUnmergedTree = true).assertExists()
    }

    // What: `scrollViewCarriesItsWrittenId` draws ScrollViewPane and finds its ScrollView by `view`.
    // Why: `view` is the id written on the ScrollView element in the example.
    @Test
    fun scrollViewCarriesItsWrittenId() {
        composeTestRule.setContent {
            ScrollViewPane(ScrollViewPaneState())
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("view", useUnmergedTree = true).assertExists()
    }

    // What: `listViewCarriesItsWrittenId` draws ListViewExample and finds its list by `results`.
    // Why: the song list is named `results` in the example and its rows sit inside it.
    @Test
    fun listViewCarriesItsWrittenId() {
        composeTestRule.setContent {
            ListViewExample(ListViewExampleState())
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("results", useUnmergedTree = true).assertExists()
    }

    // What: `conditionalAndRepeatedRootsCarryTheirOwnIdsNotRoot` draws WrittenIds and finds both roots.
    // Why: an `if` element and a `for` row with written ids must answer under those ids and never under `root`.
    @Test
    fun conditionalAndRepeatedRootsCarryTheirOwnIdsNotRoot() {
        composeTestRule.setContent {
            WrittenIds(WrittenIdsState())
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("shown", useUnmergedTree = true).assertExists()
        composeTestRule.onAllNodesWithTag("row", useUnmergedTree = true).assertCountEquals(2)
        composeTestRule.onAllNodesWithTag("root", useUnmergedTree = true).assertCountEquals(0)
    }
}
