// The trial app's two lists, driven as a person and a screen reader meet them: the switch, a row tap, the drawn
// canvas in light and dark, and the row heights at double text size.

// What:     `package trial.screensonce` places the cases beside the trial screen they exercise.
// Why:      The screen and its activity live in `trial.screensonce`, so the test reaches the same names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package trial.screensonce

// What:     `import android.view.View` is Android's base view, here the Compose host that carries the accessibility
//           node provider. `ViewRootForTest` is Compose's test subclass whose `.view` gives that host.
// Why:      The screen-reader case reads the Android accessibility nodes, not only Compose's own semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from "android/view";
// import { ViewRootForTest } from "compose/ui/test";
// ```
import android.view.View
// What:     `import androidx.compose.foundation.layout` holds `Density`'s provider, the composition-local density the
//           trial screen reads for its text sizes and row heights.
// Why:      The 200% case provides a density of its own so the text scale is a fixed 2 whatever the test device runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from "compose/ui/platform";
// import { Density } from "compose/ui/unit";
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
// What:     `import androidx.compose.runtime` brings `CompositionLocalProvider` and `mutableStateOf`, the holder of
//           the font scale that the case changes while the composition stays alive.
// Why:      One composition can be measured at 100% and 200% without restarting the Activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState } from "react";
// // `useState` is the closest analogue of Compose's remembered mutable state.
// ```
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.Density
import dev.monochromatic.musicplayer.wiring.talkBackNodes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val FIRST_SONG_TITLE: String` and the three constants beside it are the invented first
//           song of the trial screen's fixed ten-thousand-song list.
// Why:      Both lists show this exact row, so the switch, the tap and the screen-reader cases name it once.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIRST_SONG_TITLE = "00001 Paper Harbour";
// ```
private const val FIRST_SONG_TITLE: String = "00001 Paper Harbour"

// What:     `private const val FIRST_SONG_LINE: String` is the supporting line of the invented first song.
// Why:      Generated rows speak title and supporting line as their accessible label.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIRST_SONG_LINE = "2:10 · −0.0 dBTP";
// ```
private const val FIRST_SONG_LINE: String = "2:10 · −0.0 dBTP"

// What:     `private const val FIFTH_SONG_TITLE: String` and `FIFTH_SONG_LINE` are the invented fifth song, which is
//           visible below the handwritten list's current fourth row when that list opens.
// Why:      The tap case needs a row the handwritten list actually composed while it opens on the current fourth row.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIFTH_SONG_TITLE = "00005 Slow Tide";
// const FIFTH_SONG_LINE = "2:14 · −4.4 dBTP";
// ```
private const val FIFTH_SONG_TITLE: String = "00005 Slow Tide"

// What:     `private const val FIFTH_SONG_LINE: String` is the invented fifth song's supporting line.
// Why:      The generated list's merged row label carries the title and this line.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIFTH_SONG_LINE = "2:14 · −4.4 dBTP";
// ```
private const val FIFTH_SONG_LINE: String = "2:14 · −4.4 dBTP"

// What:     `private const val FOURTH_SONG_TITLE: String` is the invented fourth song's long title, which starts
//           current because the screen's initial playing index is three.
// Why:      The tap must move the marker off the row the screen opens on.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOURTH_SONG_TITLE = "00004 A long title that does not fit on one line of a narrow phone screen";
// ```
private const val FOURTH_SONG_TITLE: String =
    "00004 A long title that does not fit on one line of a narrow phone screen"

// What:     `private const val FOURTH_SONG_LINE: String` is the invented fourth song's supporting line.
// Why:      The generated list's merged label carries the title and this line.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOURTH_SONG_LINE = "5:13 · −3.3 dBTP";
// ```
private const val FOURTH_SONG_LINE: String = "5:13 · −3.3 dBTP"

// What:     `private const val CURRENT_TRACK_STATE: String` is the spoken state a row carries while it is current.
// Why:      TalkBack and Compose semantics both read this state description on the current row.
//
// In TS you'd write (pseudocode):
// ```ts
// const CURRENT_TRACK_STATE = "Current track";
// ```
private const val CURRENT_TRACK_STATE: String = "Current track"

// What:     `private const val WAIT_LIMIT_MS: Long = 10_000` bounds one wait condition.
// Why:      A screen that stops drawing rows must fail the wait instead of hanging the Gradle run.
//
// In TS you'd write (pseudocode):
// ```ts
// const WAIT_LIMIT_MS = 10_000;
// ```
private const val WAIT_LIMIT_MS: Long = 10_000

// What:     `private const val CASE_LIMIT_MS: Long = 90_000` bounds one whole case.
// Why:      The trial screen starts its row measurement on a worker thread, so a failure must stop the case promptly.
//
// In TS you'd write (pseudocode):
// ```ts
// const CASE_LIMIT_MS = 90_000;
// ```
private const val CASE_LIMIT_MS: Long = 90_000

// What:     `private const val DOUBLE_TEXT_SCALE: Float = 2f` is Android's 200% text size.
// Why:      The trial asks how both lists stand at the largest text size Android's settings offer.
//
// In TS you'd write (pseudocode):
// ```ts
// const DOUBLE_TEXT_SCALE = 2;
// ```
private const val DOUBLE_TEXT_SCALE: Float = 2f

// What:     `private fun currentTrackRowState()` matches a node whose state description is `Current track`.
// Why:      One matcher names the spoken current state for both lists.
//
// In TS you'd write (pseudocode):
// ```ts
// const currentTrackRowState = () => matcher("stateDescription", "Current track");
// ```
private fun currentTrackRowState(): SemanticsMatcher =
    SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, CURRENT_TRACK_STATE)

// What:     `private fun hasNoStateDescription()` matches a node that publishes no state description.
// Why:      A row other than the current one must say no state at all.
//
// In TS you'd write (pseudocode):
// ```ts
// const hasNoStateDescription = () => matcher((node) => !("stateDescription" in node));
// ```
private fun hasNoStateDescription(): SemanticsMatcher =
    SemanticsMatcher("has no state description") { node ->
        !node.config.contains(SemanticsProperties.StateDescription)
    }

// What:     `private fun generatedRowLabel(title: String, line: String): String` joins a generated row's title and
//           supporting line with the comma and space the generated accessibility code puts between them.
// Why:      The generated list exposes each row as one merged content description, not as separate text nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// const generatedRowLabel = (title: string, line: string) => `${title}, ${line}`;
// ```
private fun generatedRowLabel(title: String, line: String): String = "$title, $line"

// What:     `private fun showLists(rule)` mounts the trial screen and waits until its first generated row is drawn
//           with accessible text.
// Why:      Every case starts from the generated list, whose rows arrive from a worker measurement after the first
//           frame.
//
// In TS you'd write (pseudocode):
// ```ts
// async function showLists(rule) { rule.setContent(() => <Lists />); await waitForRow("00001 Paper Harbour"); }
// ```
private fun showLists(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule) {
    rule.setContent { Lists() }
    awaitGeneratedRow(rule, FIRST_SONG_TITLE, FIRST_SONG_LINE)
}

// What:     `private fun awaitGeneratedRow(rule, title, line)` waits until a generated row with [title] and [line]
//           exists in the semantics tree.
// Why:      PhoneCheck measures ten thousand titles on a worker thread before it hands the rows to the list, so the
//           first frame has no rows yet.
//
// In TS you'd write (pseudocode):
// ```ts
// async function awaitGeneratedRow(rule, title, line) {
//   await rule.waitUntil(WAIT_LIMIT_MS, () => rule.queryAllByContentDescription(`${title}, ${line}`).length > 0);
// }
// ```
private fun awaitGeneratedRow(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    title: String,
    line: String,
) {
    rule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
        rule.onAllNodes(hasContentDescription(generatedRowLabel(title, line))).fetchSemanticsNodes().isNotEmpty()
    }
}

// What:     `private fun awaitHandwrittenRow(rule, title)` waits until the handwritten list shows [title] as text.
// Why:      The handwritten list draws its rows as text descendants rather than one merged content description.
//
// In TS you'd write (pseudocode):
// ```ts
// async function awaitHandwrittenRow(rule, title) {
//   await rule.waitUntil(WAIT_LIMIT_MS, () => rule.queryAllByText(title).length > 0);
// }
// ```
private fun awaitHandwrittenRow(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    title: String,
) {
    rule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
        rule.onAllNodes(hasText(title)).fetchSemanticsNodes().isNotEmpty()
    }
}

// What:     `private fun switchTo(rule, chip)` clicks the named list chip and waits for the list it selects.
// Why:      A real click on the chip is the user action that swaps the two lists.
//
// In TS you'd write (pseudocode):
// ```ts
// function switchTo(rule, chip) { rule.getByText(chip).click(); rule.waitForIdle(); }
// ```
private fun switchTo(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule, chip: String) {
    rule.onNodeWithText(chip).performClick()
    rule.waitForIdle()
}

// What:     `private fun composeViewOf(rule): View` returns the Android view behind the Compose test tree.
// Why:      The screen-reader case reads Android's accessibility node tree from that view.
//
// In TS you'd write (pseudocode):
// ```ts
// const composeViewOf = (rule) => (rule.getRootNode().root as ViewRootForTest).view;
// ```
private fun composeViewOf(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): View {
    val root = rule.onRoot().fetchSemanticsNode()
    return (root.root as ViewRootForTest).view
}

// What:     `private fun scrollOffsetOf(rule): Float` reads the vertical scroll position, in pixels, from the one
//           node that publishes a scroll range.
// Why:      Both lists move through Android's scroll axis, so that value tells how far a fling ran.
//
// In TS you'd write (pseudocode):
// ```ts
// const scrollOffsetOf = (rule) => rule.getByScrollRange().scrollAxisRange.value();
// ```
private fun scrollOffsetOf(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): Float {
    val node = rule.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.VerticalScrollAxisRange))
        .fetchSemanticsNode()
    return node.config[SemanticsProperties.VerticalScrollAxisRange].value()
}

// What:     `private fun flingTheList(rule)` sends one upward fling gesture over the list.
// Why:      It is the same gesture in both lists, so the momentum it starts is what can be compared.
//
// In TS you'd write (pseudocode):
// ```ts
// const flingTheList = (rule) => rule.getByScrollRange().swipeUp();
// ```
private fun flingTheList(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule) {
    rule.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.VerticalScrollAxisRange))
        .performTouchInput { swipeUp() }
    rule.waitForIdle()
}

// What:     `class SideBySideListsWiringTest` groups the trial screen's user-level cases.
// Why:      These cases prove the screen a person holds, not the generator's internals.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("Lists side by side", () => { /* click, picture, screen reader cases */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h800dp-mdpi")
class SideBySideListsWiringTest {
    // What:     `val composeTestRule = createComposeRule()` hosts each case's composition in an empty Activity.
    // Why:      The trial screen is an ordinary Composable root that the rule can draw and click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `@Test fun bothListsShowTheSameSongsAndTheSwitchAndATapMarkTheRow()` drives both lists by real clicks.
    // Why:      It shows that the two lists show the same invented songs, the switch swaps them, and a tap marks a
    //           row as current in each and in what a screen reader hears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("both lists show the same songs and a tap marks the row", () => { show; click Handwritten; click row; ... });
    // ```
    @Test(timeout = CASE_LIMIT_MS)
    fun bothListsShowTheSameSongsAndTheSwitchAndATapMarkTheRow() {
        showLists(composeTestRule)
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .assert(hasNoStateDescription())
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FOURTH_SONG_TITLE, FOURTH_SONG_LINE)))
            .assert(currentTrackRowState())
        switchTo(composeTestRule, "Handwritten")
        awaitHandwrittenRow(composeTestRule, FOURTH_SONG_TITLE)
        composeTestRule.onNodeWithText(FOURTH_SONG_TITLE).assert(currentTrackRowState())
        composeTestRule.onNodeWithText(FIFTH_SONG_TITLE).assert(hasNoStateDescription())
        composeTestRule.onNodeWithText(FIFTH_SONG_TITLE).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(FIFTH_SONG_TITLE).assert(currentTrackRowState())
        switchTo(composeTestRule, "Generated")
        awaitGeneratedRow(composeTestRule, FIFTH_SONG_TITLE, FIFTH_SONG_LINE)
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIFTH_SONG_TITLE, FIFTH_SONG_LINE)))
            .assert(currentTrackRowState())
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .assert(hasNoStateDescription())
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .assert(currentTrackRowState())
        switchTo(composeTestRule, "Handwritten")
        awaitHandwrittenRow(composeTestRule, FIRST_SONG_TITLE)
        composeTestRule.onNodeWithText(FIRST_SONG_TITLE).assert(currentTrackRowState())
    }

    // What:     `@Test fun theScreenReaderHearsTheCurrentRowInEachList()` reads Android's accessibility nodes.
    // Why:      Compose's semantics are what Android hands TalkBack; this checks the node tree TalkBack walks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("TalkBack nodes carry the current row", () => { show; inspect talkBackNodes(view); ... });
    // ```
    @Test(timeout = CASE_LIMIT_MS)
    fun theScreenReaderHearsTheCurrentRowInEachList() {
        showLists(composeTestRule)
        val generatedNodes = talkBackNodes(composeViewOf(composeTestRule))
        val generatedCurrent = generatedNodes.filter { node ->
            node.info.stateDescription?.toString() == CURRENT_TRACK_STATE
        }
        assertNotNull(
            "the generated list gives TalkBack a current-track node",
            generatedCurrent.firstOrNull { node ->
                node.info.contentDescription?.toString()
                    ?.contains(generatedRowLabel(FOURTH_SONG_TITLE, FOURTH_SONG_LINE)) == true
            },
        )
        switchTo(composeTestRule, "Handwritten")
        awaitHandwrittenRow(composeTestRule, FOURTH_SONG_TITLE)
        val handwrittenNodes = talkBackNodes(composeViewOf(composeTestRule))
        val handwrittenCurrent = handwrittenNodes.filter { node ->
            node.info.stateDescription?.toString() == CURRENT_TRACK_STATE
        }
        assertEquals("one handwritten row is current", 1, handwrittenCurrent.size)
        assertTrue(
            "the handwritten list gives TalkBack the current row's title as a text node",
            handwrittenNodes.any { node ->
                node.info.text?.toString()?.contains(FOURTH_SONG_TITLE) == true
            },
        )
        assertTrue(
            "the handwritten list gives TalkBack the current row's supporting line as a text node",
            handwrittenNodes.any { node ->
                node.info.text?.toString()?.contains(FOURTH_SONG_LINE) == true
            },
        )
    }

    // What:     `@Test fun theGeneratedListDrawsItsLightCanvas()` captures the drawn screen in the light scheme.
    // Why:      A list drawn on a blank or black canvas would not be the player's light screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("light canvas is white", () => { show; capture; expect(pixel).toBe(white) });
    // ```
    // What:     `@Test fun aFlingOnEitherListRunsToItsEnd()` flings each list and checks it kept moving after the
    //           finger left and then stopped.
    // Why:      A fling that ends where the finger lifted feels dead; both lists must use Android's fling momentum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a fling runs to its end in both lists", () => { ... });
    // ```
    @Test(timeout = CASE_LIMIT_MS)
    fun aFlingOnEitherListRunsToItsEnd() {
        showLists(composeTestRule)
        val generatedBefore = scrollOffsetOf(composeTestRule)
        flingTheList(composeTestRule)
        val generatedAfter = scrollOffsetOf(composeTestRule)
        assertTrue(
            "the generated fling continues past the drag: before=$generatedBefore after=$generatedAfter",
            generatedAfter - generatedBefore > 1500f,
        )
        composeTestRule.mainClock.advanceTimeBy(1000)
        composeTestRule.waitForIdle()
        assertEquals("the generated fling comes to rest", generatedAfter, scrollOffsetOf(composeTestRule), 0.5f)
        switchTo(composeTestRule, "Handwritten")
        awaitHandwrittenRow(composeTestRule, FOURTH_SONG_TITLE)
        val handwrittenBefore = scrollOffsetOf(composeTestRule)
        flingTheList(composeTestRule)
        val handwrittenAfter = scrollOffsetOf(composeTestRule)
        assertTrue(
            "the handwritten fling continues past the drag: before=$handwrittenBefore after=$handwrittenAfter",
            handwrittenAfter - handwrittenBefore > 1500f,
        )
        composeTestRule.mainClock.advanceTimeBy(1000)
        composeTestRule.waitForIdle()
        assertEquals("the handwritten fling comes to rest", handwrittenAfter, scrollOffsetOf(composeTestRule), 0.5f)
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theGeneratedListDrawsItsLightCanvas() {
        showLists(composeTestRule)
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        assertEquals(
            "the light canvas draws white at the bottom right",
            0xFFFFFFFF.toInt(),
            pixels[pixels.width - 2, pixels.height - 2].toArgb(),
        )
    }

    // What:     `@Test fun theGeneratedListDrawsItsDarkCanvas()` captures the drawn screen in the dark scheme.
    // Why:      The trial's dark screen must draw on the player's pure-black canvas, not stay light.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("dark canvas is black", () => { show; capture; expect(pixel).toBe(black) });
    // ```
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w400dp-h800dp-night-mdpi")
    fun theGeneratedListDrawsItsDarkCanvas() {
        showLists(composeTestRule)
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        assertEquals(
            "the dark canvas draws black at the bottom right",
            0xFF000000.toInt(),
            pixels[pixels.width - 2, pixels.height - 2].toArgb(),
        )
    }

    // What:     `@Test fun bothListsGrowAtDoubleTextSizeAndStillMarkATap()` changes the font scale from 100% to 200%.
    // Why:      At Android's largest text size the generated row heights must grow with its text, and both lists must
    //           still show their rows and mark a tapped row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("both lists grow at 200% text and still tap", () => { ... });
    // ```
    @Test(timeout = CASE_LIMIT_MS)
    fun bothListsGrowAtDoubleTextSizeAndStillMarkATap() {
        val scaleState = mutableStateOf(1f)
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(density = inherited.density, fontScale = scaleState.value),
            ) {
                Lists()
            }
        }
        awaitGeneratedRow(composeTestRule, FIRST_SONG_TITLE, FIRST_SONG_LINE)
        val ordinaryHeight = composeTestRule
            .onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .fetchSemanticsNode().boundsInRoot.height
        composeTestRule.runOnIdle { scaleState.value = DOUBLE_TEXT_SCALE }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            val height = composeTestRule
                .onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
                .fetchSemanticsNode().boundsInRoot.height
            height > ordinaryHeight * 1.2f
        }
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasContentDescription(generatedRowLabel(FIRST_SONG_TITLE, FIRST_SONG_LINE)))
            .assert(currentTrackRowState())
        switchTo(composeTestRule, "Handwritten")
        awaitHandwrittenRow(composeTestRule, FIRST_SONG_TITLE)
        composeTestRule.onNodeWithText(FIRST_SONG_TITLE).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(FIRST_SONG_TITLE).assert(currentTrackRowState())
    }
}
