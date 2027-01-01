// What: Robolectric screens that open, move, close and focus the Slint popup support through real clicks,
// keys and the Android back dispatcher.
// Why: a popup's close policy and focus return are things a user meets, not properties of a helper function.
package screensonce.runtime

// What: `androidx.activity.ComponentActivity` hosts the popup so the test can press Android's Back.
// Why: Compose's popup dismisses on back through the activity's OnBackPressedDispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from '@androidx/activity';
// ```
import androidx.activity.ComponentActivity
// What: `androidx.compose.foundation` supplies the trigger click, background, size and offset modifiers.
// Why: the test drives a real click on a trigger and reads the status text it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background, clickable } from '@compose/foundation';
// import { Box, Column, requiredSize, size } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.focusGroup
import android.view.MotionEvent
import org.robolectric.shadow.api.Shadow
import org.robolectric.shadows.ShadowWindowManagerImpl
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
// What: `androidx.compose.material3` supplies the Material environment and the status text.
// Why: the popup runs in the app's Material theme and the test reads the status word from the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime` remembers the popup state and screen status.
// Why: the popup and its state survive recomposition while the test clicks around them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui` supplies the modifier and the key type.
// Why: focus requesters, test tags and Escape key input are attached through them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.test` drives clicks, focus, key presses and back presses.
// Why: the test asserts what the listener sees after each action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertDoesNotExist, assertIsDisplayed, assertIsFocused, assertIsNotFocused, assertTextEquals, click, createAndroidComposeRule, onNodeWithTag, performClick, performKeyInput, performTouchInput, pressKey, requestFocus, swipeUp, swipeWithVelocity } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.test.swipeWithVelocity
// What: `androidx.compose.ui.unit.dp` sizes the test window and popup in logical pixels.
// Why: at mdpi one dp equals one Slint logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric annotations run the drawn cases under the real Compose renderer.
// Why: the behavior must hold on the renderer the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PopupBehaviorState` holds the pieces one behavior screen uses across a test's actions.
// Why: the test reads whether a row was clicked and the popup's open status after real input.
//
// In TS you'd write (pseudocode):
// ```ts
// type PopupBehaviorState = { popup: SlintPopupWindowState; rowClicked: () => boolean };
// ```
private class PopupBehaviorState {
    // The popup state the screen shows.
    lateinit var popup: SlintPopupWindowState
    // The trigger's focus requester.
    lateinit var triggerFocus: FocusRequester
    // Whether the popup's row was clicked.
    var rowClicked: Boolean = false
    // Whether the background area outside the popup was clicked.
    var backgroundClicked: Boolean = false
}

// What: `TallPopupState` holds one tall-menu screen's popup state and the row that was clicked.
// Why: a drag and a tap on the same tall menu must show whether the popup stayed open and which row ran.
//
// In TS you'd write (pseudocode):
// ```ts
// type TallPopupState = { popup: SlintPopupWindowState; clickedRow: number };
// ```
private class TallPopupState {
    // The popup state the tall menu shows.
    lateinit var popup: SlintPopupWindowState
    // Index of the menu row last clicked, or -1 before any row ran.
    var clickedRow: Int = -1
}

// What: `tapOutsidePopup` sends the outside touch Android delivers to the popup window's own view.
// Why: Robolectric's touch injection reaches the activity window and does not route the popup's outside touch.
//
// In TS you'd write (pseudocode):
// ```ts
// function tapOutsidePopup(rule) { const views = Shadow.extract(rule.activity.windowManager).getViews(); const popup = views.find(v => v instanceof PopupLayout); popup.dispatchTouchEvent(outsideDown); }
// ```
private fun tapOutsidePopup(rule: androidx.compose.ui.test.junit4.AndroidComposeTestRule<*, ComponentActivity>) {
    val shadow = Shadow.extract<ShadowWindowManagerImpl>(rule.activity.windowManager)
    val popup = shadow.views.firstOrNull { view -> view.javaClass.name.contains("PopupLayout") }
        ?: error("no open popup window")
    val x = popup.width + 20f
    val y = popup.height + 20f
    val event = MotionEvent.obtain(0L, 0L, MotionEvent.ACTION_DOWN, x, y, 0)
    popup.dispatchTouchEvent(event)
    event.recycle()
}

// What: `pressBackOnPopup` sends Android's back key to the popup window's own view.
// Why: Android delivers back to the focused popup window; Robolectric does not route the activity back press there.
//
// In TS you'd write (pseudocode):
// ```ts
// function pressBackOnPopup(rule) { const popup = findPopupLayout(rule); popup.dispatchKeyEvent(new KeyEvent(DOWN, KEYCODE_BACK)); popup.dispatchKeyEvent(new KeyEvent(UP, KEYCODE_BACK)); }
// ```
private fun pressBackOnPopup(rule: androidx.compose.ui.test.junit4.AndroidComposeTestRule<*, ComponentActivity>) {
    val shadow = Shadow.extract<ShadowWindowManagerImpl>(rule.activity.windowManager)
    val popup = shadow.views.firstOrNull { view -> view.javaClass.name.contains("PopupLayout") }
        ?: error("no open popup window")
    val down = android.view.KeyEvent(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.KEYCODE_BACK)
    popup.dispatchKeyEvent(down)
    val up = android.view.KeyEvent(android.view.KeyEvent.ACTION_UP, android.view.KeyEvent.KEYCODE_BACK)
    popup.dispatchKeyEvent(up)
}

// What: `SlintPopupBehaviorTest` exercises the popup close policies, focus and back gesture.
// Why: Slint and Android users close popups with clicks, Escape and Back, and focus must come back.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintPopupBehaviorTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPopupBehaviorTest {
    // What: `rule` starts an activity with Compose so the test can also send Android's Back.
    // Why: a popup's back dismissal is provided through the activity's back dispatcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createAndroidComposeRule<ComponentActivity>();
    // ```
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    // What: `setBehaviorScreen(policy)` draws a trigger, status word and one-row popup.
    // Why: each policy case needs the same real clickable nodes and only the close policy differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setBehaviorScreen(policy: SlintPopupClosePolicy): PopupBehaviorState { ... }
    // ```
    private fun setBehaviorScreen(
        policy: SlintPopupClosePolicy,
        returnFocus: FocusRequester? = null,
        passReturnFocus: Boolean = true,
        focusHost: Boolean = false,
    ): PopupBehaviorState {
        // The state the test inspects after its actions.
        val behavior = PopupBehaviorState()
        // The trigger's focus requester, shared with the popup's focus return.
        val triggerFocus = FocusRequester()
        behavior.triggerFocus = triggerFocus
        rule.setContent {
            MaterialTheme {
                val popup = remember {
                    SlintPopupWindowState().also { behavior.popup = it }
                }
                val rootFocus = remember { FocusRequester() }
                CompositionLocalProvider(LocalSlintRootFocus provides rootFocus) {
                val screen = @Composable {
                Box(
                    Modifier
                        .requiredSize(400.dp, 300.dp)
                        .background(Color.White)
                        .focusRequester(rootFocus)
                        .focusGroup()
                        .testTag("background"),
                ) {
                    Box(
                        Modifier
                            .offset(100.dp, 10.dp)
                            .size(80.dp, 40.dp)
                            .background(Color.Red)
                            .focusable()
                            .testTag("first"),
                    )
                    Box(
                        Modifier
                            .offset(10.dp, 10.dp)
                            .size(80.dp, 40.dp)
                            .background(Color.Blue)
                            .focusRequester(triggerFocus)
                            .focusable()
                            .testTag("trigger")
                            .clickable { popup.show() },
                    )
                    Text(
                        text = if (popup.isOpen) "OPEN" else "CLOSED",
                        modifier = Modifier.offset(10.dp, 270.dp).testTag("status"),
                    )
                    SlintPopupWindow(
                        state = popup,
                        x = 200f,
                        y = 120f,
                        windowWidth = 400f,
                        windowHeight = 300f,
                        width = 180f,
                        height = 120f,
                        closePolicy = policy,
                        returnFocus = if (passReturnFocus) (returnFocus ?: triggerFocus) else null,
                        modifier = Modifier.testTag("popup"),
                    ) {
                        Box(
                            Modifier
                                .fillMaxSize()
                                .background(Color(0xFFFFFF00))
                                .testTag("row0")
                                .semantics { contentDescription = "Play" }
                                .clickable { behavior.rowClicked = true },
                        )
                    }
                }
                }
                if (focusHost) {
                    SlintFocusHost { screen() }
                } else {
                    screen()
                }
                }
            }
        }
        rule.waitForIdle()
        return behavior
    }

    // What: `setTallMenuScreen(policy)` draws a twelve-row menu taller than the 400 by 300 window.
    // Why: scrolling a tall menu is the case where a lift after a drag accidentally closed the popup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setTallMenuScreen(policy: SlintPopupClosePolicy): TallPopupState { ... }
    // ```
    private fun setTallMenuScreen(policy: SlintPopupClosePolicy): TallPopupState {
        // The state the test inspects after its gestures.
        val behavior = TallPopupState()
        rule.setContent {
            MaterialTheme {
                val popup = remember {
                    SlintPopupWindowState(initialOpen = true).also { behavior.popup = it }
                }
                Box(
                    Modifier
                        .requiredSize(400.dp, 300.dp)
                        .background(Color.White)
                        .testTag("background"),
                ) {
                    Text(
                        text = if (popup.isOpen) "OPEN" else "CLOSED",
                        modifier = Modifier.offset(10.dp, 270.dp).testTag("status"),
                    )
                    SlintPopupWindow(
                        state = popup,
                        x = 20f,
                        y = 20f,
                        windowWidth = 400f,
                        windowHeight = 300f,
                        width = 280f,
                        height = Float.NaN,
                        closePolicy = policy,
                        modifier = Modifier.testTag("popup"),
                    ) {
                        Column(Modifier.background(Color(0xFFFFFF00))) {
                            for (index in 0 until 12) {
                                Box(
                                    Modifier
                                        .size(280.dp, 40.dp)
                                        .testTag("menu-row$index")
                                        .semantics { contentDescription = "Row $index" }
                                        .clickable { behavior.clickedRow = index },
                                )
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        return behavior
    }

    // What: `defaultCloseOnClickClosesOnInsideOutsideAndEscape` checks Slint's default close policy.
    // Why: Slint's default closes a popup on a click inside, a click outside and Escape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('default close-on-click', () => { ... });
    // ```
    @Test
    fun defaultCloseOnClickClosesOnInsideOutsideAndEscape() {
        // The behavior screen with the default policy.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClick)
        // Open the popup with a real click.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        rule.onNodeWithTag("popup").assertIsFocused()
        // A click inside runs the row and closes the popup.
        rule.onNodeWithTag("row0").performTouchInput { click() }
        rule.waitForIdle()
        if (!behavior.rowClicked) throw AssertionError("the row click did not run")
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("popup").assertDoesNotExist()
        // A click outside closes the popup.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        tapOutsidePopup(rule)
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        // Escape closes the popup.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
    }

    // What: `closeOnClickOutsideKeepsInsideClicksOpen` checks Slint's close-on-click-outside policy.
    // Why: an inside click must leave the popup open while an outside click and Escape close it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('close-on-click-outside', () => { ... });
    // ```
    @Test
    fun closeOnClickOutsideKeepsInsideClicksOpen() {
        // The behavior screen with click-outside only.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClickOutside)
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("row0").performTouchInput { click() }
        rule.waitForIdle()
        if (!behavior.rowClicked) throw AssertionError("the row click did not run")
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        tapOutsidePopup(rule)
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
    }

    // What: `noAutoCloseStaysOpenUntilClosed` checks Slint's no-auto-close policy.
    // Why: a popup with no-auto-close ignores inside and outside clicks and Escape until close() is called.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('no-auto-close', () => { ... });
    // ```
    @Test
    fun noAutoCloseStaysOpenUntilClosed() {
        // The behavior screen with no automatic close.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.NoAutoClose)
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("row0").performTouchInput { click() }
        rule.waitForIdle()
        if (!behavior.rowClicked) throw AssertionError("the row click did not run")
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        tapOutsidePopup(rule)
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        // Programmatic close() is the only way out.
        rule.runOnUiThread { behavior.popup.close() }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
    }

    // What: `focusGoesBackToThePreviouslyFocusedElementWithoutAReturnRequester` checks the same round trip.
    // Why: a generated PopupWindow names no return element, so the popup keeps the previous focus node itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus comes back without a requester', () => { ... });
    // ```
    @Test
    fun focusGoesBackToThePreviouslyFocusedElementWithoutAReturnRequester() {
        // The behavior screen with no return requester passed to the popup.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClick, passReturnFocus = false)
        // Put keyboard focus on the trigger first.
        rule.runOnIdle { behavior.triggerFocus.requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("trigger").assertIsFocused()
        // Opening moves focus into the popup.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").assertIsFocused()
        // Closing with Escape returns focus to the trigger it came from.
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("trigger").assertIsFocused()
    }

    // What: `focusGoesIntoThePopupAndComesBackToTheTrigger` checks the focus round trip.
    // Why: Slint takes focus from the parent when a popup opens and gives it back to the same element on close.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus goes in and comes back', () => { ... });
    // ```
    @Test
    fun focusGoesIntoThePopupAndComesBackToTheTrigger() {
        // The behavior screen with the default close policy.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClick)
        // Put keyboard focus on the trigger first.
        rule.runOnIdle { behavior.triggerFocus.requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("trigger").assertIsFocused()
        // Opening moves focus into the popup.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").assertIsFocused()
        rule.onNodeWithTag("trigger").assertIsNotFocused()
        // Closing with Escape returns focus to where it was.
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("trigger").assertIsFocused()
    }

    // What: `popupOpeningWithAFocusHostLeavesFocusOffTheFirstStopAndReturnsIt` checks the hidden focus sink.
    // Why: clearing focus with the view focus manager lets Compose focus the first stop again; the sink keeps focus
    // off it while the popup is open and the trigger still gets focus back when the popup closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus host sink keeps focus off the first stop', () => { ... });
    // ```
    @Test
    fun popupOpeningWithAFocusHostLeavesFocusOffTheFirstStopAndReturnsIt() {
        // The behavior screen with a focus host and no explicit return requester.
        val behavior = setBehaviorScreen(
            SlintPopupClosePolicy.CloseOnClick,
            passReturnFocus = false,
            focusHost = true,
        )
        // Put keyboard focus on the trigger first.
        rule.runOnIdle { behavior.triggerFocus.requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("trigger").assertIsFocused()
        // Opening moves focus into the popup and leaves the first stop in the parent unfocused.
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").assertIsFocused()
        rule.onNodeWithTag("first").assertIsNotFocused()
        rule.onNodeWithTag("trigger").assertIsNotFocused()
        // Closing returns focus to the trigger.
        rule.onNodeWithTag("popup").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("trigger").assertIsFocused()
    }

    // What: `androidBackGestureClosesThePopupAndReturnsFocus` checks Android's back dismissal.
    // Why: on Android the back gesture takes the place of Escape, and focus still comes back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('back closes the popup', () => { ... });
    // ```
    @Test
    fun androidBackGestureClosesThePopupAndReturnsFocus() {
        // The behavior screen with the default close policy.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClick)
        rule.runOnIdle { behavior.triggerFocus.requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("popup").assertIsFocused()
        // Press Android's Back on the popup window.
        pressBackOnPopup(rule)
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("trigger").assertIsFocused()
    }

    // What: `draggingATallMenuLeavesItOpenAndShowsOtherRows` scrolls the tall menu with a real touch.
    // Why: lifting the finger after a scroll must not close the menu under the listener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('dragging a tall menu leaves it open', () => { ... });
    // ```
    @Test
    fun draggingATallMenuLeavesItOpenAndShowsOtherRows() {
        // The tall menu screen under the default close policy.
        val behavior = setTallMenuScreen(SlintPopupClosePolicy.CloseOnClick)
        rule.onNodeWithTag("popup", useUnmergedTree = true).performTouchInput {
            swipeUp(startY = bottom - 10f, endY = top + 10f, durationMillis = 300L)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
        if (!behavior.popup.isOpen) throw AssertionError("the dragged menu closed")
        rule.onNodeWithTag("menu-row11", useUnmergedTree = true).assertIsDisplayed()
        if (behavior.clickedRow != -1) {
            throw AssertionError("the drag ran row ${behavior.clickedRow}")
        }
    }

    // What: `tappingARowInATallMenuRunsItAndClosesTheMenu` checks a real tap still selects a row.
    // Why: a tap on a row must run the row first and close the menu after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tapping a row runs it and closes the menu', () => { ... });
    // ```
    @Test
    fun tappingARowInATallMenuRunsItAndClosesTheMenu() {
        // The tall menu screen under the default close policy.
        val behavior = setTallMenuScreen(SlintPopupClosePolicy.CloseOnClick)
        rule.onNodeWithTag("menu-row0", useUnmergedTree = true).performTouchInput { click() }
        rule.waitForIdle()
        if (behavior.clickedRow != 0) throw AssertionError("row 0 did not run, clicked ${behavior.clickedRow}")
        rule.onNodeWithTag("status").assertTextEquals("CLOSED")
        rule.onNodeWithTag("popup").assertDoesNotExist()
    }

    // What: `draggingAwayFromARowLeavesTheMenuOpen` drags a finger off the row it went down on.
    // Why: a finger dragged away cancels the row's click, so the release must not close the menu either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('dragging away from a row leaves the menu open', () => { ... });
    // ```
    @Test
    fun draggingAwayFromARowLeavesTheMenuOpen() {
        // The one-row behavior screen under the default close policy.
        val behavior = setBehaviorScreen(SlintPopupClosePolicy.CloseOnClick)
        rule.onNodeWithTag("trigger").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("row0").performTouchInput {
            down(Offset(centerX, centerY))
            advanceEventTime(16L)
            moveTo(Offset(centerX + 50f, centerY + 30f))
            advanceEventTime(16L)
            up()
        }
        rule.waitForIdle()
        if (behavior.rowClicked) throw AssertionError("the dragged-away row click ran")
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
    }

    // What: `tappingTheMenuToStopAFlingLeavesItOpen` stops a fling with a real tap.
    // Why: a tap that only stops a fling must not close the menu as a row click would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tapping to stop a fling leaves the menu open', () => { ... });
    // ```
    @Test
    fun tappingTheMenuToStopAFlingLeavesItOpen() {
        // The tall menu screen under the default close policy.
        val behavior = setTallMenuScreen(SlintPopupClosePolicy.CloseOnClick)
        rule.onNodeWithTag("popup", useUnmergedTree = true).performTouchInput {
            swipeWithVelocity(
                start = Offset(centerX, bottom - 10f),
                end = Offset(centerX, top + 10f),
                endVelocity = 12_000f,
                durationMillis = 40L,
            )
            advanceEventTime(16L)
            down(Offset(centerX, centerY))
            advanceEventTime(16L)
            up()
        }
        rule.waitForIdle()
        if (!behavior.popup.isOpen) throw AssertionError("the tap that stopped the fling closed the menu")
        rule.onNodeWithTag("status").assertTextEquals("OPEN")
    }
}
