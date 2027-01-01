// Android accessibility-node checks for the generated Search query field: TalkBack is given its name once, empty and
// filled.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `searchRoute` and the node helper beside the slider wiring tests.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.view.View` is the Android view whose accessibility provider answers node requests.
// Why:      The test asks Android for the nodes TalkBack receives, not only Compose's merged semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from "android/view";
// ```
import android.view.View

// What:     `import androidx.compose.foundation.layout.Box` gives the Search page an empty deck slot.
// Why:      `searchRoute` takes a deck composable, and these cases draw the page alone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.ui.Modifier` describes layout for the empty deck slot.
// Why:      The deck slot takes a modifier even when it draws nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// const modifier = {};
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.ViewRootForTest` exposes the Compose host view in tests.
// Why:      `talkBackNodes` walks the view's accessibility node provider.
//
// In TS you'd write (pseudocode):
// ```ts
// const view = root.testView;
// ```
import androidx.compose.ui.platform.ViewRootForTest

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` hosts each case's page.
// Why:      The page is rendered for real so Compose builds the Android accessibility tree it would ship.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "compose/ui-test-junit4";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onRoot` locates the composition root.
// Why:      The root's view is what Android asks for accessibility nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// const root = getByTestId("root");
// ```
import androidx.compose.ui.test.onRoot

// What:     `import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL` is the field's accessible name.
// Why:      The test reads the same label the field sets, so the check follows the product's text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SEARCH_FIELD_LABEL } from "./core/SearchPageModel";
// ```
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL

// What:     `import dev.monochromatic.musicplayer.core.SearchState` picks the page state drawn beside the field.
// Why:      The field is in the header, which every Search state draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SearchState } from "./core/SearchResults";
// ```
import dev.monochromatic.musicplayer.core.SearchState

// What:     `import dev.monochromatic.musicplayer.playerTheme` applies the app's colors to the page.
// Why:      The real page is wrapped in the same theme the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from "./PlayerTheme";
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.searchRoute` draws the generated Search page under test.
// Why:      Rendering the real route makes Compose emit the same accessibility nodes the app emits.
//
// In TS you'd write (pseudocode):
// ```ts
// import { searchRoute } from "./SearchAccess";
// ```
import dev.monochromatic.musicplayer.searchRoute

// What:     `import org.junit.Assert.assertEquals` compares node counts and text.
// Why:      The cases assert the label appears once and the field still carries the typed value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "bun:test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` checks the field is still editable.
// Why:      The field must remain a typeable edit box, not only a name.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(field.editable).toBe(true);
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Rule` marks the Compose test rule.
// Why:      JUnit starts and cleans the composition around each case.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit manages the test fixture.
// ```
import org.junit.Rule

// What:     `import org.junit.Test` marks each case.
// Why:      The cases run under JUnit's runner.
//
// In TS you'd write (pseudocode):
// ```ts
// test("...", () => {});
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` selects the Robolectric runner.
// Why:      Robolectric supplies the Android framework the Compose view needs on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // Run under the Robolectric harness.
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` runs the cases without a device.
// Why:      The wiring tests use the host JVM's Android runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.annotation.Config` sets the device width for the cover layout.
// Why:      The page draws its cover arrangement at the qualifier's narrow width.
//
// In TS you'd write (pseudocode):
// ```ts
// // @Config(qualifiers = COVER_LIGHT)
// ```
import org.robolectric.annotation.Config

// What:     `private const val TYPED_QUERY: String = "Aurora"` is the filled-query word under test.
// Why:      The filled case proves the value is separate from the name and still spoken once.
//
// In TS you'd write (pseudocode):
// ```ts
// const TYPED_QUERY = "Aurora";
// ```
private const val TYPED_QUERY: String = "Aurora"

/** Class name Android gives the typeable query field. */
private const val EDIT_TEXT_CLASS: String = "android.widget.EditText"

/** Counts every occurrence of [label] in the node text and content description Android gives TalkBack. */
private fun labelOccurrences(nodes: List<TalkBackNode>, label: String): Int =
    nodes.sumOf { node ->
        /** All spoken strings on this one node. */
        val spoken: List<String> = listOfNotNull(
            node.info.text?.toString(),
            node.info.contentDescription?.toString(),
        )
        spoken.sumOf { text -> text.split(label).size - 1 }
    }

/** The single typeable EditText node among [this] accessibility nodes. */
private fun List<TalkBackNode>.editBoxes(): List<TalkBackNode> =
    filter { node -> node.info.className?.toString() == EDIT_TEXT_CLASS }

/** The wrapper test class for the Search field's Android accessibility nodes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
class SearchFieldSpeechWiringTest {
    /** Compose test rule that hosts each case's Search page. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Shows the Search page over [query] and returns the Compose view Android answers accessibility requests from. */
    private fun showSearch(query: String): View {
        composeTestRule.setContent {
            playerTheme {
                searchRoute(
                    creaseWidthPx = null,
                    state = SearchState.EmptyQuery,
                    query = query,
                    onQueryChange = { },
                    onBack = { },
                    onClear = { },
                    onOpenResult = { },
                    currentTrackIndex = null,
                    deck = { Box(modifier = Modifier) },
                    fold = flatCrease(),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** Root semantics node of the rendered screen. */
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** The empty field is still a typeable edit box and gives TalkBack its name once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theEmptyFieldIsOneTypeableEditBoxWithItsNameOnce() {
        /** Compose view Android answers accessibility requests from. */
        val view: View = showSearch(query = "")
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(view)
        /** The query field's Android node. */
        val field: TalkBackNode = tree.editBoxes().single()
        assertTrue("the empty field is editable", field.info.isEditable)
        assertTrue("the empty field is enabled", field.info.isEnabled)
        assertEquals("the empty field has no typed text", "", field.info.text?.toString().orEmpty())
        assertEquals(
            "TalkBack is given the field's name once when empty",
            1,
            labelOccurrences(tree, SEARCH_FIELD_LABEL),
        )
    }

    /** The filled field carries the typed word and gives TalkBack its name once beside it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFilledFieldCarriesTheWordAndItsNameOnce() {
        /** Compose view Android answers accessibility requests from. */
        val view: View = showSearch(query = TYPED_QUERY)
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(view)
        /** The query field's Android node. */
        val field: TalkBackNode = tree.editBoxes().single()
        assertTrue("the filled field is editable", field.info.isEditable)
        assertEquals("the field carries the typed word", TYPED_QUERY, field.info.text?.toString())
        assertEquals(
            "TalkBack is given the field's name once with a word in it",
            1,
            labelOccurrences(tree, SEARCH_FIELD_LABEL),
        )
    }
}
