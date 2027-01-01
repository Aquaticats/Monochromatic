// What: checks that real Android key presses deliver modifier keys with Slint's text and that two quick Shift taps are
// reported through a FocusScope's capture callbacks.
// Why: Slint's root key scope hands modifier key events to the player's key map, where double Shift opens Search
// (D106 and D217), so Android's generated screens must deliver the same events.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box` and `fillMaxSize` host the test window's focus scope.
// Why: the root scope fills a real drawn window and receives keys through Compose's focus path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
// What: `androidx.compose.runtime.Composable` marks the test screen composable.
// Why: `rule.setContent` draws a composable, not a plain function.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` carries the size, fill and test tag of the root scope.
// Why: the scope must be a real laid-out node in the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.input.key.Key` names each key the test presses.
// Why: real key events enter Compose by their typed key values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.platform.testTag` names the root node the test sends keys to.
// Why: `performKeyInput` targets a drawn node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives real key presses and reads the Compose window.
// Why: the test sends keys through the same input path a phone keyboard uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onRoot, performKeyInput, pressKey } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
// What: `androidx.compose.ui.unit.dp` sizes the test window.
// Why: a drawn window needs a nonzero size for layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric run the Compose renderer on the host JVM.
// Why: the key delivery comes from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `KeyDeliveryState` records the Slint key events that reach a focused scope's capture callbacks.
// Why: the test compares what a player's root key handler receives with Slint's own key text.
//
// In TS you'd write (pseudocode):
// ```ts
// class KeyDeliveryState { rootScope = new SlintFocusScopeState(); pressed = []; released = []; }
// ```
private class KeyDeliveryState {
    // The focused scope that captures every key.
    val rootScope = SlintFocusScopeState()
    // Key events received on key press.
    val pressed: MutableList<SlintKeyEvent> = mutableListOf()
    // Key events received on key release.
    val released: MutableList<SlintKeyEvent> = mutableListOf()

    init {
        rootScope.focusOnClick = false
        rootScope.focusOnTabNavigation = false
        rootScope.captureKeyPressed = { event ->
            pressed.add(event)
            SlintEventResult.Reject
        }
        rootScope.captureKeyReleased = { event ->
            released.add(event)
            SlintEventResult.Reject
        }
    }
}

// What: `KeyDeliveryScreen` draws one focused scope that records its keys.
// Why: the test presses real keys at the window and inspects the scope's callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun KeyDeliveryScreen(state: KeyDeliveryState) { Box(Modifier.requiredSize(320.dp, 240.dp)) { SlintFocusScope(state.rootScope, Modifier.fillMaxSize().testTag("root-scope")) } }
// ```
@Composable
private fun KeyDeliveryScreen(state: KeyDeliveryState) {
    Box(modifier = Modifier.fillMaxSize()) {
        SlintFocusScope(
            state = state.rootScope,
            modifier = Modifier.fillMaxSize().testTag("root-scope"),
        )
    }
}

// What: `DoubleShiftScreenState` feeds each key event to one double-Shift detector and counts completed taps.
// Why: a listener pressing Shift twice quickly opens Search, and other key sequences must not.
//
// In TS you'd write (pseudocode):
// ```ts
// class DoubleShiftScreenState { detector = new SlintDoubleShift(); rootScope = new SlintFocusScopeState(); nowMillis = 0; searchOpens = 0; }
// ```
private class DoubleShiftScreenState {
    // The detector the app's key adapter drives.
    val detector = SlintDoubleShift()
    // The focused scope that receives every key.
    val rootScope = SlintFocusScopeState()
    // The clock the detector reads in milliseconds.
    var nowMillis: Long = 0L
    // How many double taps completed.
    var searchOpens: Int = 0

    init {
        rootScope.focusOnClick = false
        rootScope.focusOnTabNavigation = false
        rootScope.captureKeyPressed = { event ->
            if (detector.keyPressed(event, nowMillis)) {
                searchOpens += 1
            }
            SlintEventResult.Reject
        }
        rootScope.captureKeyReleased = { event ->
            if (detector.keyReleased(event, nowMillis)) {
                searchOpens += 1
            }
            SlintEventResult.Reject
        }
    }
}

// What: `DoubleShiftScreen` draws one focused scope wired to the double-Shift detector.
// Why: the test presses real Shift keys and reads how many times the listener's Search opens.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun DoubleShiftScreen(state: DoubleShiftScreenState) { Box(Modifier.requiredSize(320.dp, 240.dp)) { SlintFocusScope(state.rootScope, Modifier.fillMaxSize().testTag("root-scope")) } }
// ```
@Composable
private fun DoubleShiftScreen(state: DoubleShiftScreenState) {
    Box(modifier = Modifier.fillMaxSize()) {
        SlintFocusScope(
            state = state.rootScope,
            modifier = Modifier.fillMaxSize().testTag("root-scope"),
        )
    }
}

// What: `SlintModifierKeysTest` checks modifier key delivery and double-Shift detection with real key input.
// Why: these are the keyboard paths Slint's root key scope gives the player's key map.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintModifierKeysTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h300dp-mdpi")
class SlintModifierKeysTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: key input goes through the real Compose renderer and focus system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `pressKeyAtRoot(key)` presses and releases one key at the root window.
    // Why: a real keyboard sends both edges, which the root capture callbacks observe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pressKeyAtRoot(key) { rule.onRoot().performKeyInput { pressKey(key) } }
    // ```
    private fun pressKeyAtRoot(key: Key) {
        rule.onRoot().performKeyInput {
            pressKey(key)
        }
    }

    // What: `modifierKeysAloneArriveWithSlintsKeyText` checks every modifier key's text reaches the focused scope.
    // Why: Slint reports modifier keys as events of their own and the player's key map reads their text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('modifier keys arrive with Slint text', () => { ... });
    // ```
    @Test
    fun modifierKeysAloneArriveWithSlintsKeyText() {
        // The scope state that records every key event.
        val state = KeyDeliveryState()
        rule.setContent {
            KeyDeliveryScreen(state)
        }
        rule.waitForIdle()
        rule.runOnIdle { state.rootScope.focus() }
        rule.waitForIdle()
        // Each Compose modifier key and the Slint key text it must carry.
        val cases = listOf(
            Key.ShiftLeft to SlintKey.Shift,
            Key.ShiftRight to SlintKey.ShiftR,
            Key.CtrlLeft to SlintKey.Control,
            Key.CtrlRight to SlintKey.ControlR,
            Key.AltLeft to SlintKey.Alt,
            Key.AltRight to SlintKey.AltGr,
            Key.CapsLock to SlintKey.CapsLock,
            Key.MetaLeft to SlintKey.Meta,
            Key.MetaRight to SlintKey.MetaR,
        )
        for ((key, expectedText) in cases) {
            state.pressed.clear()
            state.released.clear()
            pressKeyAtRoot(key)
            rule.waitForIdle()
            if (state.pressed.map { it.text } != listOf(expectedText)) {
                throw AssertionError("press of $key should carry Slint text [$expectedText], got [${state.pressed.map { it.text }}]")
            }
            if (state.released.map { it.text } != listOf(expectedText)) {
                throw AssertionError("release of $key should carry Slint text [$expectedText], got [${state.released.map { it.text }}]")
            }
        }
    }

    // What: `twoQuickShiftTapsOpenSearchThroughTheCaptureCallbacks` checks both Shift keys count as taps.
    // Why: D106 opens Search on two quick presses and releases of Shift with no other key between.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('two quick Shift taps open Search', () => { ... });
    // ```
    @Test
    fun twoQuickShiftTapsOpenSearchThroughTheCaptureCallbacks() {
        // The detector screen's state.
        val state = DoubleShiftScreenState()
        rule.setContent {
            DoubleShiftScreen(state)
        }
        rule.waitForIdle()
        rule.runOnIdle { state.rootScope.focus() }
        rule.waitForIdle()
        state.nowMillis = 0L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        state.nowMillis = 100L
        pressKeyAtRoot(Key.ShiftRight)
        rule.waitForIdle()
        if (state.searchOpens != 1) {
            throw AssertionError("two quick Shift taps should open Search once, opened ${state.searchOpens}")
        }
    }

    // What: `slowShiftTapsAndAnOtherKeyBetweenThemDoNotOpenSearch` checks the 400 ms limit and interruption.
    // Why: D106 counts only two clean taps within 400 ms with no other key between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('slow or interrupted Shift taps do nothing', () => { ... });
    // ```
    @Test
    fun slowShiftTapsAndAnOtherKeyBetweenThemDoNotOpenSearch() {
        // The detector screen's state.
        val state = DoubleShiftScreenState()
        rule.setContent {
            DoubleShiftScreen(state)
        }
        rule.waitForIdle()
        rule.runOnIdle { state.rootScope.focus() }
        rule.waitForIdle()
        // Taps 401 ms apart miss the 400 ms window.
        state.nowMillis = 0L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        state.nowMillis = 401L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        if (state.searchOpens != 0) {
            throw AssertionError("Shift taps 401 ms apart must not open Search, opened ${state.searchOpens}")
        }
        // A key between two quick taps cancels the double tap.
        state.nowMillis = 1000L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        state.nowMillis = 1050L
        pressKeyAtRoot(Key.X)
        rule.waitForIdle()
        state.nowMillis = 1100L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        if (state.searchOpens != 0) {
            throw AssertionError("a key between two Shift taps must not open Search, opened ${state.searchOpens}")
        }
        // A Shift held while another key is pressed is a chord, not a tap.
        state.nowMillis = 2000L
        rule.onRoot().performKeyInput {
            keyDown(Key.ShiftLeft)
        }
        rule.waitForIdle()
        state.nowMillis = 2050L
        rule.onRoot().performKeyInput {
            pressKey(Key.X)
        }
        rule.waitForIdle()
        state.nowMillis = 2100L
        rule.onRoot().performKeyInput {
            keyUp(Key.ShiftLeft)
        }
        rule.waitForIdle()
        state.nowMillis = 2150L
        pressKeyAtRoot(Key.ShiftLeft)
        rule.waitForIdle()
        if (state.searchOpens != 0) {
            throw AssertionError("Shift held with another key must not count as a tap, opened ${state.searchOpens}")
        }
    }

    // What: `aHeldShiftWithRepeatsIsNotADoubleTap` checks repeated presses of a held Shift do not complete.
    // Why: holding Shift sends auto-repeats which must not open Search; Compose's test key input cannot set repeat,
    // so this edge builds the same Slint event through the mapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a held Shift with repeats is not a double tap', () => { ... });
    // ```
    @Test
    fun aHeldShiftWithRepeatsIsNotADoubleTap() {
        // The detector under test.
        val detector = SlintDoubleShift()
        // A Shift press event repeated by the platform.
        val repeated = SlintKeyEvent(text = SlintKey.Shift, repeat = true)
        // The first press at 0 ms starts the hold.
        if (detector.keyPressed(SlintKeyEvent(text = SlintKey.Shift), 0L)) {
            throw AssertionError("a first Shift press cannot complete a double tap")
        }
        if (detector.keyPressed(repeated, 30L)) {
            throw AssertionError("a repeated Shift press cannot complete a double tap")
        }
        if (detector.keyPressed(repeated, 60L)) {
            throw AssertionError("a repeated Shift press cannot complete a double tap")
        }
        // The clean release leaves the first tap remembered.
        if (detector.keyReleased(SlintKeyEvent(text = SlintKey.Shift), 80L)) {
            throw AssertionError("one Shift tap cannot complete a double tap")
        }
        // A quick second clean tap completes it.
        if (detector.keyPressed(SlintKeyEvent(text = SlintKey.Shift), 100L)) {
            throw AssertionError("a Shift press cannot complete a double tap on its own")
        }
        if (!detector.keyReleased(SlintKeyEvent(text = SlintKey.Shift), 140L)) {
            throw AssertionError("a second quick Shift tap should complete a double tap")
        }
    }
}
