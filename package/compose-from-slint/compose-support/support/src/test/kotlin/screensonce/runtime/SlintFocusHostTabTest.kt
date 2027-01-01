// What: Compose tests for a generated focus area standing beside hand-written controls in one window.
// Why: Tab must walk a generated area in Slint order and still leave it for the controls beside it, while a generated
//      screen alone in its window keeps Slint's wrapping order.
package screensonce.runtime

// What: `androidx.activity.ComponentActivity` hosts the Compose window so Android's own Tab handling runs.
// Why: a generated area among hand-written controls needs the real window focus system, not only the host's walk.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from '@androidx/activity';
// ```
import androidx.activity.ComponentActivity
// What: `androidx.compose.ui.input.InputMode` and `InputModeManager` switch the test window into keyboard input.
// Why: Android's own Tab focus walk runs for a keyboard user, as the app's wiring tests set up.
//
// In TS you'd write (pseudocode):
// ```ts
// import { InputMode } from '@compose/ui/input';
// import type { InputModeManager } from '@compose/ui/input';
// ```
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
// What: `androidx.compose.foundation.background` paints the hand-written button boxes.
// Why: a control drawn plainly is still the focus target a keyboard tabs onto.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.focusable` makes a hand-written control a keyboard focus target.
// Why: the test needs real controls outside the generated focus host to tab to and back from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `androidx.compose.foundation.layout` supplies the row, boxes and sizes of one test window.
// Why: the hand-written buttons and the generated area stand left to right in one measured row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Row, fillMaxHeight, fillMaxSize, height, size, width } from '@compose/foundation-layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
// What: `androidx.compose.runtime` declares composables, provides composition locals and remembers scope states.
// Why: each stop keeps its state and the window tells the generated area it is not the whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, SideEffect, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.Modifier` carries sizes, tags and focus modifiers.
// Why: the listener-visible controls are found by tag and made focusable through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the hand-written buttons.
// Why: a drawn box makes the control visible like the app's own buttons.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.input.key.Key` names the Tab key the test presses.
// Why: focus order must come from real key events, not calls into the focus state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.platform.LocalInputModeManager` gives the test window's keyboard switch.
// Why: switching to keyboard input is how the app's tests make the focus system active.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalInputModeManager } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalInputModeManager
// What: `androidx.compose.ui.platform.testTag` names each focus target for the test.
// Why: the test checks which control holds focus after each key press.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` gives the hand-written controls a button role and spoken name.
// Why: a real button is recognizable as a button to TalkBack and to the focus order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role, contentDescription, role, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.test` drives real key input and reads which node holds focus.
// Why: the cases act as a keyboard user and assert the focused stop after every press.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertIsFocused, createAndroidComposeRule, isFocused, onAllNodes, onNodeWithTag, onRoot, performKeyInput, pressKey, requestFocus, withKeyDown } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.withKeyDown
// What: `androidx.compose.ui.unit.dp` sizes the test window and controls in logical pixels.
// Why: at mdpi one dp is one logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric run the Compose renderer on the host JVM.
// Why: the focus order comes from the real Compose focus system.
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

// What: `GeneratedStopSpec` names one generated stop and whether it is enabled.
// Why: the cases vary which stops the generated area offers without changing its host.
//
// In TS you'd write (pseudocode):
// ```ts
// type GeneratedStopSpec = { tag: string; enabled: boolean };
// ```
private data class GeneratedStopSpec(
    val tag: String,
    val enabled: Boolean = true,
)

// What: `HandWrittenButton` draws a plain focusable button outside any generated focus host.
// Why: the generated area stands between two hand-written controls in one window.
//
// In TS you'd write (pseudocode):
// ```ts
// function HandWrittenButton({ tag }) { return <Box tabIndex={0} role="button" aria-label={tag} />; }
// ```
@Composable
private fun HandWrittenButton(tag: String) {
    Box(
        modifier = Modifier
            .size(80.dp, 48.dp)
            .background(Color.LightGray)
            .focusable()
            .semantics {
                role = Role.Button
                contentDescription = tag
            }
            .testTag(tag),
    )
}

// What: `GeneratedStop` draws one generated FocusScope with its enabled flag.
// Why: a generated screen's stop is a real SlintFocusScope inside the shared host.
//
// In TS you'd write (pseudocode):
// ```ts
// function GeneratedStop({ tag, enabled }) {
//   const state = useMemo(() => new SlintFocusScopeState(), []);
//   useEffect(() => { state.enabled = enabled; }, [enabled]);
//   return <SlintFocusScope state={state} modifier={testTag(tag)} />;
// }
// ```
@Composable
private fun GeneratedStop(spec: GeneratedStopSpec) {
    // The stop's focus state, kept while the test presses keys.
    val state = remember { SlintFocusScopeState() }
    SideEffect {
        if (state.enabled != spec.enabled) {
            state.enabled = spec.enabled
        }
    }
    SlintFocusScope(
        state = state,
        modifier = Modifier.testTag(spec.tag),
    )
}

// What: `GeneratedArea` draws a generated screen's focus host over the given stops.
// Why: the generator wraps a screen that reaches a FocusScope in SlintFocusHostScope and this is what it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// function GeneratedArea({ stops }) {
//   return <SlintFocusHostScope><Row>{stops.map((s) => <Box weight={1}><GeneratedStop {...s} /></Box>)}</Row></SlintFocusHostScope>;
// }
// ```
@Composable
private fun GeneratedArea(stops: List<GeneratedStopSpec>) {
    SlintFocusHostScope {
        Row(modifier = Modifier.fillMaxSize()) {
            for (stop in stops) {
                Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                    GeneratedStop(stop)
                }
            }
        }
    }
}

// What: `WindowWithGeneratedArea` lays a hand-written button, a generated area, and another hand-written button in
//       one horizontal window row.
// Why: left-to-right reading is the order Tab must follow and right-to-left is the Shift+Tab order, and the app says
//      the generated area is not the whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// function WindowWithGeneratedArea({ stops }) {
//   return <CompositionLocalProvider value={LocalSlintFocusWholeWindow: false}>
//     <Row><HandWrittenButton tag="before" /><GeneratedArea stops={stops} /><HandWrittenButton tag="after" /></Row>
//   </CompositionLocalProvider>;
// }
// ```
@Composable
private fun WindowWithGeneratedArea(stops: List<GeneratedStopSpec>) {
    CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
        Row(modifier = Modifier.width(320.dp).height(48.dp)) {
            HandWrittenButton("before")
            Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                GeneratedArea(stops)
            }
            HandWrittenButton("after")
        }
    }
}

// What: `SlintFocusHostTabTest` checks Tab and Shift+Tab across a generated area among hand-written controls.
// Why: the host must keep Slint's order inside and hand on to Compose's order at its edges, wrapping only when the
//      generated screen is the whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintFocusHostTabTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h300dp-mdpi")
class SlintFocusHostTabTest {
    // What: `rule` starts the Compose test window and drives real key input.
    // Why: the focus order is read from the rendered tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createAndroidComposeRule<ComponentActivity>();
    // ```
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    // What: `inputModes` switches the composed window into keyboard input.
    // Why: the focus walk is watched the way the app's keyboard tests watch it.
    private lateinit var inputModes: InputModeManager

    // What: `show(content)` draws the test window and switches it into keyboard input.
    // Why: each case needs the real Android Compose view focused for its Tab key presses.
    private fun show(content: @Composable () -> Unit) {
        rule.setContent {
            inputModes = LocalInputModeManager.current
            content()
        }
        rule.waitForIdle()
        rule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        rule.waitForIdle()
    }

    // What: `pressTab()` presses and releases Tab at the window root.
    // Why: that is how a keyboard user walks focus forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pressTab() { rule.onRoot().performKeyInput({ pressKey(Key.Tab) }); }
    // ```
    private fun pressTab() {
        rule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
    }

    // What: `pressShiftTab()` presses Shift+Tab at the window root.
    // Why: that is how a keyboard user walks focus backward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pressShiftTab() { rule.onRoot().performKeyInput({ withKeyDown(Key.ShiftLeft, () => pressKey(Key.Tab)) }); }
    // ```
    private fun pressShiftTab() {
        rule.onRoot().performKeyInput {
            withKeyDown(Key.ShiftLeft) {
                pressKey(Key.Tab)
            }
        }
    }

    // What: `focusedTag()` reads the tag of the one node that holds keyboard focus.
    // Why: a listener sees one focus ring at a time, and its tag says which stop it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function focusedTag(): string { return rule.onAllNodes(isFocused()).fetchSemanticsNodes().single().config.testTag; }
    // ```
    private fun focusedTag(): String {
        // The focusable nodes Compose reports as focused.
        val focused = rule.onAllNodes(isFocused(), useUnmergedTree = true).fetchSemanticsNodes()
        if (focused.size != 1) {
            throw AssertionError(
                "expected one focused stop, found ${focused.map { node -> node.config.getOrElse(SemanticsProperties.TestTag) { "?" } }}",
            )
        }
        return focused.single().config[SemanticsProperties.TestTag]
    }

    // What: `assertFocused(tag)` checks which control holds focus.
    // Why: each step of the Tab walk names the stop a listener is on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertFocused(tag: string) { expect(focusedTag()).toBe(tag); }
    // ```
    private fun assertFocused(tag: String) {
        rule.onNodeWithTag(tag, useUnmergedTree = true).assertIsFocused()
        if (focusedTag() != tag) {
            throw AssertionError("focus should stand on $tag, not ${focusedTag()}")
        }
    }

    // What: `tabAndShiftTabCrossTheGeneratedAreaInReadingOrder` walks one window forward and back.
    // Why: Tab must visit the hand-written button before, both generated stops, and the hand-written button after, once
    //      each and left to right, and Shift+Tab must walk the same stops right to left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('Tab and Shift+Tab cross the generated area in reading order', () => { ... });
    // ```
    @Test
    fun tabAndShiftTabCrossTheGeneratedAreaInReadingOrder() {
        show {
            WindowWithGeneratedArea(listOf(GeneratedStopSpec("first"), GeneratedStopSpec("second")))
        }
        rule.onNodeWithTag("before", useUnmergedTree = true).requestFocus()
        rule.waitForIdle()
        assertFocused("before")
        pressTab()
        rule.waitForIdle()
        assertFocused("first")
        pressTab()
        rule.waitForIdle()
        assertFocused("second")
        pressTab()
        rule.waitForIdle()
        assertFocused("after")
        pressTab()
        rule.waitForIdle()
        assertFocused("before")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("after")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("second")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("first")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("before")
    }

    // What: `anAreaWithoutAStopIsPassedOver` checks an empty generated area takes no Tab press.
    // Why: a generated area that draws no focus stop must not hold the keyboard between the controls beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('an area without a stop is passed over', () => { ... });
    // ```
    @Test
    fun anAreaWithoutAStopIsPassedOver() {
        show {
            WindowWithGeneratedArea(emptyList())
        }
        rule.onNodeWithTag("before", useUnmergedTree = true).requestFocus()
        rule.waitForIdle()
        assertFocused("before")
        pressTab()
        rule.waitForIdle()
        assertFocused("after")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("before")
    }

    // What: `anAreaWhoseOnlyStopIsDisabledIsPassedOver` checks a disabled generated stop takes no Tab press.
    // Why: a disabled scope is no stop to a keyboard user and must leave the area immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('an area whose only stop is disabled is passed over', () => { ... });
    // ```
    @Test
    fun anAreaWhoseOnlyStopIsDisabledIsPassedOver() {
        show {
            WindowWithGeneratedArea(listOf(GeneratedStopSpec("off", enabled = false)))
        }
        rule.onNodeWithTag("before", useUnmergedTree = true).requestFocus()
        rule.waitForIdle()
        assertFocused("before")
        pressTab()
        rule.waitForIdle()
        assertFocused("after")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("before")
    }

    // What: `aGeneratedScreenAloneInItsWindowWrapsAsSlintDoes` checks the whole-window case keeps Slint's wrap.
    // Why: a generated screen filling the window has no control outside it, so Tab must go round its stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a generated screen alone in its window wraps as Slint does', () => { ... });
    // ```
    @Test
    fun aGeneratedScreenAloneInItsWindowWrapsAsSlintDoes() {
        show {
            GeneratedArea(listOf(GeneratedStopSpec("first"), GeneratedStopSpec("second")))
        }
        rule.onNodeWithTag("first", useUnmergedTree = true).requestFocus()
        rule.waitForIdle()
        assertFocused("first")
        pressTab()
        rule.waitForIdle()
        assertFocused("second")
        pressTab()
        rule.waitForIdle()
        assertFocused("first")
        pressShiftTab()
        rule.waitForIdle()
        assertFocused("second")
    }
}
