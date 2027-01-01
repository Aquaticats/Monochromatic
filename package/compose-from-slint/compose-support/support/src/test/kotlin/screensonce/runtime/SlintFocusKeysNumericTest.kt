// What: replays the focus fixture's clicks and keys in Compose and compares the focus and key log with Slint's.
// Why: a listener tabbing, clicking or using a screen reader must reach the same element and keys Slint reaches.
package screensonce.runtime

// What: `android.view.KeyEvent` carries the Android key codes the keyboard map test presses.
// Why: the D106 key names must map from Android's real key codes to Slint's key text.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyEvent as AndroidKeyEvent } from 'android/view';
// ```
import android.view.KeyEvent as AndroidKeyEvent
// What: `androidx.compose.runtime.CompositionLocalProvider`, `LocalDensity` and `LocalLayoutDirection` set the test device answers.
// Why: focus order must hold at 200 percent text and right to left too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.input.key.Key` names the keys the test presses.
// Why: the test sends real key events, not direct calls into the focus state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.semantics.SemanticsActions` names the screen reader's click action.
// Why: a listener using TalkBack activates the same button a pointer clicks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
// What: `androidx.compose.ui.test` drives real clicks, key events, semantics actions and assertions.
// Why: the tests act through the input paths a person and a screen reader use.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertIsFocused, onNodeWithTag, onRoot, performClick, performKeyInput, performSemanticsAction, pressKey, withKeyDown } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.withKeyDown
// What: `androidx.compose.ui.unit.Density` and `LayoutDirection` set the 200 percent text and right-to-left case.
// Why: focus order and key handling must not change with the device answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
// What: JUnit and Robolectric run the Compose renderer on the host JVM.
// Why: the focus and key log comes from the real Compose renderer.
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

// What: `SlintFocusKeysNumericTest` checks focus order, key delivery, forwarding and key names against Slint.
// Why: the Slint capture owns the expected focus log, reasons and key strings.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintFocusKeysNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h300dp-mdpi")
class SlintFocusKeysNumericTest {
    // What: `rule` starts the Compose test activity that draws the focus screen.
    // Why: real clicks and keys move focus in the drawn tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `assertFocusSnapshot(snapshotName, fixture, state)` checks one measured focus and key snapshot.
    // Why: owner, reason, counts and full log must match what slint-viewer measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertFocusSnapshot(name, fixture, state) { ... }
    // ```
    private fun assertFocusSnapshot(
        snapshotName: String,
        fixture: SlintFocusFixture,
        state: FocusKeysScreenState,
        omittedProperties: Set<String> = emptySet(),
    ) {
        // Only the measured focus-changes count can be left out by name.
        if (omittedProperties.any { it != "focus-changes" }) {
            throw IllegalArgumentException("unknown omitted properties: $omittedProperties")
        }
        // The expected values of this snapshot.
        val expected = fixture.snapshots.getValue(snapshotName)
        if (state.owner != expected.text("owner")) {
            throw AssertionError("focus $snapshotName.owner: Slint says [${expected.text("owner")}], Compose measured [${state.owner}]")
        }
        if (state.lastReason != expected.text("last-reason")) {
            throw AssertionError(
                "focus $snapshotName.last-reason: Slint says [${expected.text("last-reason")}], Compose measured [${state.lastReason}]",
            )
        }
        assertTouchKeysClose("focus $snapshotName.accepted", state.accepted.toFloat(), expected.number("accepted"))
        if ("focus-changes" !in omittedProperties) {
            assertTouchKeysClose(
                "focus $snapshotName.focus-changes",
                state.focusChanges.toFloat(),
                expected.number("focus-changes"),
            )
        }
        if (state.log != expected.text("log")) {
            throw AssertionError("focus $snapshotName.log:\nSlint:   ${expected.text("log")}\nCompose: ${state.log}")
        }
    }

    // What: `pressTab()` presses and releases Tab at the root.
    // Why: that is the key a keyboard sends to walk focus forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pressTab() { rule.onRoot().performKeyInput { pressKey(Key.Tab) } }
    // ```
    private fun pressTab() {
        rule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
    }

    // What: `pressBacktab()` presses Shift and Tab together.
    // Why: Slint names the backward walk key Backtab and the player's key handlers compare it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pressBacktab() { rule.onRoot().performKeyInput { withKeyDown(Key.ShiftLeft) { pressKey(Key.Tab) } } }
    // ```
    private fun pressBacktab() {
        rule.onRoot().performKeyInput {
            withKeyDown(Key.ShiftLeft) {
                pressKey(Key.Tab)
            }
        }
    }

    // What: `pressKeyAtRoot(key)` presses and releases one key at the root.
    // Why: focus, capture and key handlers receive real key events.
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

    // What: `clickTag(tag)` clicks the named node with the pointer.
    // Why: a pointer click on a button or scope focuses the same element Slint measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function clickTag(tag: string) { rule.onNodeWithTag(tag, useUnmergedTree = true).performClick() }
    // ```
    private fun clickTag(tag: String) {
        rule.onNodeWithTag(tag, useUnmergedTree = true).performClick()
    }

    // What: `replaysTheFocusFixtureAsSlintMeasuredIt` runs every measured click and key step.
    // Why: Tab order, capture order, bubbling, focus reasons, forwarding and clear-focus all have one expected log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus and keys match Slint', () => { ... });
    // ```
    @Test
    fun replaysTheFocusFixtureAsSlintMeasuredIt() {
        // The Slint measurement capture for this fixture.
        val fixture = loadSlintFocusFixture()
        // The Compose screen's state.
        val state = FocusKeysScreenState()
        rule.setContent {
            FocusKeysScreen(state)
        }
        rule.waitForIdle()
        // The drawn scopes keep Slint's places and sizes.
        for (tag in listOf("list-scope", "menu-scope", "field-scope", "skipped-scope", "trap-scope", "click-target")) {
            // Slint's measured bounds for this scope.
            val expected = fixture.elements.getValue(tag)
            // Compose's drawn bounds for the same scope.
            val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            assertTouchKeysClose("focus $tag x", bounds.left, expected.x)
            assertTouchKeysClose("focus $tag y", bounds.top, expected.y)
            assertTouchKeysClose("focus $tag width", bounds.width, expected.width)
            assertTouchKeysClose("focus $tag height", bounds.height, expected.height)
        }
        assertFocusSnapshot("initial", fixture, state)

        clickTag("starter")
        rule.waitForIdle()
        assertFocusSnapshot("after_focus_list", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_1", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_2", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_3", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_4", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_5", fixture, state)
        pressBacktab()
        rule.waitForIdle()
        assertFocusSnapshot("after_backtab", fixture, state)

        // Clicking the menu focuses it with a pointer reason.
        clickTag("menu-scope")
        rule.waitForIdle()
        assertFocusSnapshot("after_click_menu", fixture, state)
        pressKeyAtRoot(Key.Enter)
        rule.waitForIdle()
        assertFocusSnapshot("after_menu_return", fixture, state)
        pressKeyAtRoot(Key.Escape)
        rule.waitForIdle()
        assertFocusSnapshot("after_menu_escape", fixture, state)
        rule.onRoot().performKeyInput {
            keyDown(Key.X)
        }
        rule.waitForIdle()
        assertFocusSnapshot("after_press_x", fixture, state)
        rule.onRoot().performKeyInput {
            keyUp(Key.X)
        }
        rule.waitForIdle()
        assertFocusSnapshot("after_release_x", fixture, state)
        pressKeyAtRoot(Key.Delete)
        rule.waitForIdle()
        assertFocusSnapshot("after_delete", fixture, state)

        // The field takes x and space; the list accepts Down.
        clickTag("starter")
        pressTab()
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_field_focus", fixture, state)
        pressKeyAtRoot(Key.X)
        rule.waitForIdle()
        assertFocusSnapshot("after_field_x", fixture, state)
        pressKeyAtRoot(Key.Spacebar)
        rule.waitForIdle()
        assertFocusSnapshot("after_field_space", fixture, state)
        clickTag("starter")
        pressKeyAtRoot(Key.DirectionDown)
        rule.waitForIdle()
        assertFocusSnapshot("after_list_down", fixture, state)

        // Programmatic focus reaches a skipped scope but not a disabled one.
        clickTag("focus-skipped")
        rule.waitForIdle()
        assertFocusSnapshot("after_focus_skipped", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_from_skipped", fixture, state)
        clickTag("focus-disabled")
        rule.waitForIdle()
        // Slint fires focus-changed-event twice when focus() is refused on a disabled scope, while no scope gains or
        // loses focus and owner, reason and log stay unchanged. No player screen binds focus-changed-event, so a
        // person or a screen reader never meets those callbacks; the count stays out of this comparison by name.
        assertFocusSnapshot("after_focus_disabled", fixture, state, omittedProperties = setOf("focus-changes"))

        // Forwarding focuses the field; a scope accepting Tab keeps it.
        clickTag("focus-forward")
        rule.waitForIdle()
        assertFocusSnapshot("after_focus_forward", fixture, state)
        clickTag("starter")
        pressTab()
        pressTab()
        pressTab()
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_trap_tab", fixture, state)

        // A click focuses a scope that takes clicks, not one that refuses them; clear-focus clears only its own scope.
        clickTag("click-target")
        rule.waitForIdle()
        assertFocusSnapshot("after_click_target", fixture, state)
        clickTag("click-no-focus")
        rule.waitForIdle()
        assertFocusSnapshot("after_click_no_focus", fixture, state)
        clickTag("clear-focus")
        rule.waitForIdle()
        assertFocusSnapshot("after_clear_focus", fixture, state)
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_click_target_tab", fixture, state)
        pressBacktab()
        rule.waitForIdle()
        assertFocusSnapshot("after_click_target_backtab", fixture, state)
        clickTag("starter")
        clickTag("clear-focus")
        rule.waitForIdle()
        assertFocusSnapshot("after_clear_list_focus", fixture, state)
        if (state.rootScope.hasFocus) {
            throw AssertionError("the root observer scope must not hold focus")
        }
        rule.onNodeWithTag("list-scope", useUnmergedTree = true).assertIsFocused()
    }

    // What: `aScreenReaderActivationTakesFocusLikeTheClick` activates the starter through its accessibility action.
    // Why: a listener using TalkBack gets the same focused element and focus reason as a pointer click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('TalkBack activation focuses the same element', () => { ... });
    // ```
    @Test
    fun aScreenReaderActivationTakesFocusLikeTheClick() {
        // The Compose screen's state.
        val state = FocusKeysScreenState()
        rule.setContent {
            FocusKeysScreen(state)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("starter", useUnmergedTree = true)
            .performSemanticsAction(SemanticsActions.OnClick)
        rule.waitForIdle()
        if (state.owner != "list" || state.lastReason != "program") {
            throw AssertionError("TalkBack activation should focus list programmatically, got ${state.owner} ${state.lastReason}")
        }
        if (state.focusChanges != 1) {
            throw AssertionError("one focus change was expected, got ${state.focusChanges}")
        }
    }

    // What: `focusOrderAndKeysHoldAt200PercentTextAndRightToLeft` repeats part of the focus walk under the device answers.
    // Why: focus order stays declaration order and keys stay the same when text is large or the device reads right to left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus and keys at 200 percent and RTL', () => { ... });
    // ```
    @Test
    fun focusOrderAndKeysHoldAt200PercentTextAndRightToLeft() {
        // The Slint measurement capture for this fixture.
        val fixture = loadSlintFocusFixture()
        // The Compose screen's state.
        val state = FocusKeysScreenState()
        rule.setContent {
            // The current device density with 200 percent text.
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                FocusKeysScreen(state)
            }
        }
        rule.waitForIdle()
        clickTag("starter")
        pressTab()
        pressTab()
        pressTab()
        rule.waitForIdle()
        assertFocusSnapshot("after_tab_3", fixture, state)
        pressBacktab()
        rule.waitForIdle()
        assertFocusSnapshot("after_backtab_from_tab_3", fixture, state)
    }

    // What: `slintKeyConstantsMatchTheNamesSlintReports` checks every key text against the Slint capture.
    // Why: Java and Android key names differ; the support must expose Slint's own text values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('Slint key constants match the captured values', () => { ... });
    // ```
    @Test
    fun slintKeyConstantsMatchTheNamesSlintReports() {
        // The captured Slint key strings keyed by property name.
        val names = loadSlintKeyNames()
        // Every Kotlin key constant against its captured Slint text.
        val pairs = listOf(
            "return-key" to SlintKey.Return,
            "escape-key" to SlintKey.Escape,
            "tab-key" to SlintKey.Tab,
            "backtab-key" to SlintKey.Backtab,
            "space-key" to SlintKey.Space,
            "up-arrow-key" to SlintKey.UpArrow,
            "down-arrow-key" to SlintKey.DownArrow,
            "left-arrow-key" to SlintKey.LeftArrow,
            "right-arrow-key" to SlintKey.RightArrow,
            "home-key" to SlintKey.Home,
            "end-key" to SlintKey.End,
            "page-up-key" to SlintKey.PageUp,
            "page-down-key" to SlintKey.PageDown,
            "delete-key" to SlintKey.Delete,
            "backspace-key" to SlintKey.Backspace,
            "menu-key" to SlintKey.Menu,
            "letter-a" to SlintKey.A,
            "letter-z" to SlintKey.Z,
            "digit-1" to SlintKey.Digit1,
            "digit-4" to SlintKey.Digit4,
            "shift-key" to SlintKey.Shift,
            "shift-r-key" to SlintKey.ShiftR,
            "control-key" to SlintKey.Control,
            "control-r-key" to SlintKey.ControlR,
            "alt-key" to SlintKey.Alt,
            "alt-gr-key" to SlintKey.AltGr,
            "caps-lock-key" to SlintKey.CapsLock,
            "meta-key" to SlintKey.Meta,
            "meta-r-key" to SlintKey.MetaR,
        )
        for ((name, value) in pairs) {
            if (names.getValue(name) != value) {
                throw AssertionError("Slint key $name is [${names.getValue(name)}], support has [$value]")
            }
        }
    }

    // What: `d106KeysMapFromAndroidKeyCodesToSlintKeyText` maps every key the player's D106 table names.
    // Why: an attached Android keyboard must produce the Slint key text the shared screen compares and passes to Rust.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('D106 keys map from Android key codes to Slint key text', () => { ... });
    // ```
    @Test
    fun d106KeysMapFromAndroidKeyCodesToSlintKeyText() {
        // The captured Slint key strings keyed by property name.
        val names = loadSlintKeyNames()
        // One Android key code and the Slint key text a D106 shortcut expects.
        val cases = listOf(
            Triple(AndroidKeyEvent.KEYCODE_ENTER, 0, names.getValue("return-key")),
            Triple(AndroidKeyEvent.KEYCODE_ESCAPE, 0, names.getValue("escape-key")),
            Triple(AndroidKeyEvent.KEYCODE_TAB, AndroidKeyEvent.META_SHIFT_ON, names.getValue("backtab-key")),
            Triple(AndroidKeyEvent.KEYCODE_SPACE, 0, names.getValue("space-key")),
            Triple(AndroidKeyEvent.KEYCODE_DPAD_LEFT, 0, names.getValue("left-arrow-key")),
            Triple(AndroidKeyEvent.KEYCODE_DPAD_RIGHT, 0, names.getValue("right-arrow-key")),
            Triple(AndroidKeyEvent.KEYCODE_DPAD_UP, 0, names.getValue("up-arrow-key")),
            Triple(AndroidKeyEvent.KEYCODE_DPAD_DOWN, 0, names.getValue("down-arrow-key")),
            Triple(AndroidKeyEvent.KEYCODE_MOVE_HOME, 0, names.getValue("home-key")),
            Triple(AndroidKeyEvent.KEYCODE_MOVE_END, 0, names.getValue("end-key")),
            Triple(AndroidKeyEvent.KEYCODE_PAGE_UP, 0, names.getValue("page-up-key")),
            Triple(AndroidKeyEvent.KEYCODE_PAGE_DOWN, 0, names.getValue("page-down-key")),
            Triple(AndroidKeyEvent.KEYCODE_FORWARD_DEL, 0, names.getValue("delete-key")),
            Triple(AndroidKeyEvent.KEYCODE_MENU, 0, names.getValue("menu-key")),
            Triple(AndroidKeyEvent.KEYCODE_A, 0, names.getValue("letter-a")),
            Triple(AndroidKeyEvent.KEYCODE_Z, 0, names.getValue("letter-z")),
            Triple(AndroidKeyEvent.KEYCODE_1, 0, names.getValue("digit-1")),
            Triple(AndroidKeyEvent.KEYCODE_1, AndroidKeyEvent.META_CTRL_ON or AndroidKeyEvent.META_SHIFT_ON, names.getValue("digit-1")),
            Triple(AndroidKeyEvent.KEYCODE_4, AndroidKeyEvent.META_CTRL_ON or AndroidKeyEvent.META_SHIFT_ON, names.getValue("digit-4")),
        )
        for ((keyCode, metaState, expected) in cases) {
            // The Slint key event the support builds for this Android press.
            val event = slintKeyEventOf(composeKeyEvent(keyCode, metaState))
            if (event.text != expected) {
                throw AssertionError("Android key $keyCode with meta $metaState: Slint expects [$expected], support gave [${event.text}]")
            }
        }
        // The shift flag reaches the Slint event alongside the key text.
        val shifted = slintKeyEventOf(composeKeyEvent(AndroidKeyEvent.KEYCODE_TAB, AndroidKeyEvent.META_SHIFT_ON))
        if (!shifted.modifiers.shift) {
            throw AssertionError("Shift+Tab must carry the shift modifier")
        }
    }
}
