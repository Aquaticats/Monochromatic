// What: draws the touch fixture in Compose and checks its bounds and behavior against slint-viewer's measurements.
// Why: a listener touches the same target, sees the same drawn picture and gets the same click, hover, scroll and
// long-press outcomes as the Slint file.
package screensonce.runtime

// What: `androidx.compose.runtime.CompositionLocalProvider`, `LocalDensity` and `LocalLayoutDirection` set the test device answers.
// Why: the touch target must hold at 200 percent text and right to left too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.geometry.Offset` names a pointer position inside a test node.
// Why: the target test clicks outside the 32 px picture and inside its 48 dp target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
// What: `androidx.compose.ui.test` drives real clicks, drags, wheel events, key events and assertions.
// Why: the tests act through the gestures a person uses on the drawn nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { click, down, fetchSemanticsNode, onNodeWithTag, onRoot, performMouseInput, performTouchInput, swipeUp, up, moveTo, MouseButton } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.MouseButton
import androidx.compose.ui.test.click
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.test.up
// What: `androidx.compose.ui.unit.Density` sets the 200 percent text scale of the target case.
// Why: the target stays 48 dp while text grows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
// What: JUnit and Robolectric run the Compose renderer on the host JVM.
// Why: the bounds and gestures come from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `SlintTouchInputNumericTest` checks the touch fixture's bounds, events and long press against Slint.
// Why: the Slint capture owns the expected numbers and interaction outcomes.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintTouchInputNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h320dp-mdpi")
class SlintTouchInputNumericTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: the tests read real rendered bounds and drive real pointer gestures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `assertNumber(snapshot, name, actual, tolerance)` checks one measured count or coordinate.
    // Why: a failure names the snapshot and property and both numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertNumber(snapshot, name, actual, tolerance = 0.5) { ... }
    // ```
    private fun assertNumber(
        snapshotName: String,
        fixture: SlintTouchFixture,
        name: String,
        actual: Float,
        tolerance: Float = 0.5f,
    ) {
        // The value slint-viewer measured for this snapshot property.
        val expected = fixture.snapshots.getValue(snapshotName).number(name)
        assertTouchKeysClose("touch $snapshotName.$name", actual, expected, tolerance)
    }

    // What: `assertText(snapshotName, fixture, name, actual)` checks one measured log or owner string.
    // Why: the pointer log order is part of the touch contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertText(snapshotName, fixture, name, actual) { ... }
    // ```
    private fun assertText(
        snapshotName: String,
        fixture: SlintTouchFixture,
        name: String,
        actual: String,
    ) {
        // The text slint-viewer measured for this snapshot property.
        val expected = fixture.snapshots.getValue(snapshotName).text(name)
        if (actual != expected) {
            throw AssertionError("touch $snapshotName.$name: Slint says [$expected], Compose measured [$actual]")
        }
    }

    // What: `drawsTheTouchFixtureAtSlintsBoundsAndBehavesAsSlintDid` replays the measured pointer sequence.
    // Why: the finger click, right click, hover, drag, wheel and list drag all reach the same callbacks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('touch fixture matches Slint bounds and behavior', () => { ... });
    // ```
    @Test
    fun drawsTheTouchFixtureAtSlintsBoundsAndBehavesAsSlintDid() {
        // The Slint measurement capture for this fixture.
        val fixture = loadSlintTouchFixture()
        // The Compose screen's state.
        val state = TouchInputScreenState()
        rule.setContent {
            TouchInputScreen(state)
        }
        rule.waitForIdle()
        // The picture and the scroll elements keep Slint's places and sizes.
        for (tag in listOf("picture", "probe", "scroll-blocker", "scroll-list")) {
            // Slint's measured bounds for this element.
            val expected = fixture.elements.getValue(tag)
            // Compose's drawn bounds for the same element.
            val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            assertTouchKeysClose("touch $tag x", bounds.left, expected.x)
            assertTouchKeysClose("touch $tag y", bounds.top, expected.y)
            assertTouchKeysClose("touch $tag width", bounds.width, expected.width)
            assertTouchKeysClose("touch $tag height", bounds.height, expected.height)
        }
        // The touch area over the 32 px picture has a target of at least 48 dp centered on the picture.
        val picture = fixture.elements.getValue("picture")
        val smallTarget = rule.onNodeWithTag("small-touch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTouchKeysClose("small target center x", smallTarget.left + smallTarget.width / 2f, picture.x + picture.width / 2f)
        assertTouchKeysClose("small target center y", smallTarget.top + smallTarget.height / 2f, picture.y + picture.height / 2f)
        if (smallTarget.width < 48f || smallTarget.height < 48f) {
            throw AssertionError("small target must be at least 48 dp, was ${smallTarget.width} x ${smallTarget.height}")
        }

        // A touch outside the 32 px picture but inside its 48 dp target still clicks it.
        rule.onNodeWithTag("small-touch", useUnmergedTree = true).performTouchInput {
            click(Offset(2f, 2f))
        }
        rule.waitForIdle()
        assertNumber("after_small_click", fixture, "small-clicks", state.smallClicks.toFloat())
        val pictureAfter = rule.onNodeWithTag("picture", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTouchKeysClose("picture width after click", pictureAfter.width, picture.width)
        assertTouchKeysClose("picture height after click", pictureAfter.height, picture.height)

        // A left click on the probe fires down, clicked and then up, and records the local pointer.
        rule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            press()
            release()
        }
        rule.waitForIdle()
        assertNumber("after_probe_left_click", fixture, "probe-clicks", state.probeClicks.toFloat())
        assertNumber("after_probe_left_click", fixture, "probe-downs", state.probeDowns.toFloat())
        assertNumber("after_probe_left_click", fixture, "probe-ups", state.probeUps.toFloat())
        assertNumber("after_probe_left_click", fixture, "probe-hover-changes", state.probeHoverChanges.toFloat())
        assertNumber("after_probe_left_click", fixture, "probe-pressed-changes", state.probePressedChanges.toFloat())
        assertNumber("after_probe_left_click", fixture, "probe-last-mouse-x", state.probeLastMouseX)
        assertNumber("after_probe_left_click", fixture, "probe-last-mouse-y", state.probeLastMouseY)
        assertNumber("after_probe_left_click", fixture, "probe-last-pressed-x", state.probeLastPressedX)
        assertNumber("after_probe_left_click", fixture, "probe-last-pressed-y", state.probeLastPressedY)
        assertText("after_probe_left_click", fixture, "probe-log", state.probeLog)

        // A right click reports its button and does not click or press the probe.
        rule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            press(MouseButton.Secondary)
            release(MouseButton.Secondary)
        }
        rule.waitForIdle()
        assertNumber("after_probe_right_click", fixture, "probe-clicks", state.probeClicks.toFloat())
        assertNumber("after_probe_right_click", fixture, "probe-downs", state.probeDowns.toFloat())
        assertNumber("after_probe_right_click", fixture, "probe-ups", state.probeUps.toFloat())
        assertNumber("after_probe_right_click", fixture, "probe-right-downs", state.probeRightDowns.toFloat())
        assertNumber("after_probe_right_click", fixture, "probe-pressed-changes", state.probePressedChanges.toFloat())
        assertText("after_probe_right_click", fixture, "probe-log", state.probeLog)

        // Hover enters and leaves without clicking.
        rule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
        }
        rule.waitForIdle()
        rule.onRoot().performMouseInput {
            moveTo(Offset(230f, 90f))
        }
        rule.waitForIdle()
        assertNumber("after_probe_unhover", fixture, "probe-hover-changes", state.probeHoverChanges.toFloat())
        assertNumber("after_probe_unhover", fixture, "probe-clicks", state.probeClicks.toFloat())

        // A left drag released inside the probe still clicks it, as Slint's TouchArea measured.
        rule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            press()
            moveTo(Offset(110f, 72f))
            release()
        }
        rule.waitForIdle()
        assertNumber("after_probe_drag", fixture, "probe-clicks", state.probeClicks.toFloat())
        assertNumber("after_probe_drag", fixture, "probe-downs", state.probeDowns.toFloat())
        assertNumber("after_probe_drag", fixture, "probe-ups", state.probeUps.toFloat())
        assertNumber("after_probe_drag", fixture, "probe-last-mouse-x", state.probeLastMouseX)
        assertNumber("after_probe_drag", fixture, "probe-last-mouse-y", state.probeLastMouseY)
        assertText("after_probe_drag", fixture, "probe-log", state.probeLog)

        // A wheel at the blocker's center lands on the list drawn above it and reaches the row's scroll handler.
        rule.onNodeWithTag("blocker-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            scroll(50f)
        }
        rule.waitForIdle()
        assertNumber("after_blocker_scroll", fixture, "blocker-scrolls", state.blockerScrolls.toFloat())
        assertNumber("after_blocker_scroll", fixture, "row-scrolls", state.rowScrolls.toFloat())
        assertNumber("after_blocker_scroll", fixture, "list-y", state.listY)

        // A wheel over a row is rejected by the row and scrolls the list by another 50 px.
        rule.onNodeWithTag("scroll-list", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            scroll(50f)
        }
        rule.waitForIdle()
        assertNumber("after_list_scroll", fixture, "row-scrolls", state.rowScrolls.toFloat())
        assertNumber("after_list_scroll", fixture, "list-y", state.listY)

        // A finger that scrolls the list must not click the row it started on.
        rule.onNodeWithTag("scroll-list", useUnmergedTree = true).performTouchInput {
            swipeUp()
        }
        rule.waitForIdle()
        assertNumber("after_list_drag", fixture, "row-clicks", state.rowClicks.toFloat())
        if (state.listY >= -50f) {
            throw AssertionError("the list should have scrolled further after the swipe, list-y was ${state.listY}")
        }
    }

    // What: `tappingARowStillClicksIt` checks a stationary finger on a list row plays the row.
    // Why: cancelling clicks on a scroll must not stop a plain tap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a row tap still clicks', () => { ... });
    // ```
    @Test
    fun tappingARowStillClicksIt() {
        // The Compose screen's state.
        val state = TouchInputScreenState()
        rule.setContent {
            TouchInputScreen(state)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("row-touch-0", useUnmergedTree = true).performTouchInput {
            click()
        }
        rule.waitForIdle()
        if (state.rowClicks != 1) {
            throw AssertionError("a tap on a row should click it once, clicks were ${state.rowClicks}")
        }
    }

    // What: `longPressOpensTheMenuLikeARightClick` holds a finger still and checks the release plays nothing.
    // Why: the player's row timer opens the menu on a long press and suppresses the click on release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('long press opens the menu and does not play', () => { ... });
    // ```
    @Test
    fun longPressOpensTheMenuLikeARightClick() {
        // The long-press case's state.
        val state = LongPressScreenState()
        // The hold length the fixture's timer uses.
        val longPressMillis = 400L
        rule.setContent {
            LongPressScreen(state, longPressMillis)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("row-touch", useUnmergedTree = true).performTouchInput {
            down(center)
        }
        // Let the press compose and start the hold before moving the clock past it.
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(longPressMillis - 100L)
        rule.waitForIdle()
        if (state.menuOpens != 0) {
            throw AssertionError("a hold shorter than $longPressMillis ms must not open the menu, opened ${state.menuOpens}")
        }
        rule.mainClock.advanceTimeBy(200L)
        rule.waitForIdle()
        if (state.menuOpens != 1) {
            throw AssertionError("a long press should open the menu once, opened ${state.menuOpens}")
        }
        rule.onNodeWithTag("row-touch", useUnmergedTree = true).performTouchInput {
            up()
        }
        rule.waitForIdle()
        if (state.plays != 0) {
            throw AssertionError("the release after a long press must not play, plays were ${state.plays}")
        }
    }

    // What: `rightClickOpensTheMenuWithoutWaiting` right-clicks a row and checks the menu opens without playing.
    // Why: a mouse right click opens immediately on the press and its release plays nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right click opens the menu', () => { ... });
    // ```
    @Test
    fun rightClickOpensTheMenuWithoutWaiting() {
        // The row's state.
        val state = LongPressScreenState()
        rule.setContent {
            LongPressScreen(state)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("row-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            press(MouseButton.Secondary)
            release(MouseButton.Secondary)
        }
        rule.waitForIdle()
        if (state.menuOpens != 1) {
            throw AssertionError("a right click should open the menu once, opened ${state.menuOpens}")
        }
        if (state.plays != 0) {
            throw AssertionError("a right click must not play the row, plays were ${state.plays}")
        }
    }

    // What: `aTouchTargetKeepsTheHeightOfTallerContent` checks a touch area holding content taller than 48 dp.
    // Why: in an unbounded list item the target must keep the content's height instead of locking it to 48 dp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('touch target keeps taller content height', () => { ... });
    // ```
    @Test
    fun aTouchTargetKeepsTheHeightOfTallerContent() {
        // The touch area's state.
        val state = SlintTouchAreaState()
        // Draw the tall content inside its touch area in a lazy list.
        rule.setContent {
            TouchContentHeightScreen(state)
        }
        // Wait for the first layout pass.
        rule.waitForIdle()
        // The content's drawn bounds.
        val content = rule.onNodeWithTag("tall-content", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The touch target's drawn bounds.
        val target = rule.onNodeWithTag("tall-touch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The content is taller than the 48 dp touch target.
        assertTrue("tall content height was ${content.height}, expected more than 48", content.height > 48f)
        // The target is at least as tall as the content it holds.
        assertTrue(
            "touch target height ${target.height} should keep content height ${content.height}",
            target.height >= content.height - 0.5f,
        )
    }

    // What: `theTouchTargetIsAtLeast48DpAt200PercentTextAndRightToLeft` checks the target and picture at the device edges.
    // Why: D214 keeps the picture as drawn while a listener with a finger and large text still hits the target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('target is 48 dp while picture stays 32 at 200 percent and RTL', () => { ... });
    // ```
    @Test
    fun theTouchTargetIsAtLeast48DpAt200PercentTextAndRightToLeft() {
        // The screen state of the target case.
        val state = TouchInputScreenState()
        rule.setContent {
            // The current device density with 200 percent text.
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                TouchTargetScreen(state)
            }
        }
        rule.waitForIdle()
        // The case root's origin in the test window.
        val root = rule.onNodeWithTag("touch-target-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The picture stays 32 px at its physical place.
        val picture = rule.onNodeWithTag("picture", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTouchKeysClose("picture x", picture.left - root.left, 48f)
        assertTouchKeysClose("picture y", picture.top - root.top, 48f)
        assertTouchKeysClose("picture width", picture.width, 32f)
        assertTouchKeysClose("picture height", picture.height, 32f)
        // The touch target is 48 dp and centered on that picture.
        val target = rule.onNodeWithTag("small-touch", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTouchKeysClose("target width", target.width, 48f)
        assertTouchKeysClose("target height", target.height, 48f)
        assertTouchKeysClose("target center x", target.left - root.left + target.width / 2f, 64f)
        assertTouchKeysClose("target center y", target.top - root.top + target.height / 2f, 64f)
        // A touch at the target's top-left corner hits outside the picture and still clicks.
        rule.onNodeWithTag("small-touch", useUnmergedTree = true).performTouchInput {
            click(Offset(2f, 2f))
        }
        rule.waitForIdle()
        if (state.smallClicks != 1) {
            throw AssertionError("the edge of the 48 dp target should click, clicks were ${state.smallClicks}")
        }
        // A touch outside the target clicks nothing.
        rule.onRoot().performTouchInput {
            click(Offset(root.left + 92f, root.top + 92f))
        }
        rule.waitForIdle()
        if (state.smallClicks != 1) {
            throw AssertionError("a touch outside the target should not click, clicks were ${state.smallClicks}")
        }
    }
}
