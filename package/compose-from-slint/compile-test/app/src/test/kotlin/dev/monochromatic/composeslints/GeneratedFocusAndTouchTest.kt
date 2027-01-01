package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the Material defaults generated screens read.
// Why: generated text and accessibility colours come from Material 3 in the app and in the test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the 200 percent and right-to-left case.
// Why: the device answers around a screen must not change its focus order or drawn places.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.ui.geometry.Offset` names a pointer position in the window.
// Why: moving the mouse off a touch area must clear its hover state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
// What: `androidx.compose.ui.input.key.Key` names the keys the tests press.
// Why: Tab, Shift+Tab, arrows, Return, Escape and Ctrl+F arrive as real Compose key events.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `LocalDensity` and `LocalLayoutDirection` build the larger-text right-to-left device.
// Why: the same generated screen is drawn once with doubled text and mirrored reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `Role`, `SemanticsActions` and `SemanticsProperties` read what TalkBack receives.
// Why: a focus stop speaks as a button and its default action runs the written activation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role, SemanticsActions, SemanticsProperties } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `androidx.compose.ui.test.*` drives clicks, keys, mouse, touch, the clock and assertions.
// Why: the tests act as a listener and read back the generated screen's state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, down, onAllNodesWithTag, onNodeWithContentDescription, onNodeWithTag, onRoot, performClick, performKeyInput, performMouseInput, performSemanticsAction, performTouchInput, pressKey, withKeyDown } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.MouseButton
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.click
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.up
import androidx.compose.ui.test.withKeyDown
// What: `Density` and `LayoutDirection` set the 200 percent text and right-to-left device answers.
// Why: the last case checks the generated screens hold at those device settings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
// What: `dev.monochromatic.composeslints.screens.*` imports the generated windows and state classes.
// Why: the tests draw the exact Kotlin the generator wrote from each focus and touch example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusList, FocusListState, FocusRow, FocusRowState, RootKeyScope, RootKeyScopeState, TouchEvents, TouchEventsState, TouchLongPress, TouchLongPressState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FocusList
import dev.monochromatic.composeslints.screens.FocusListState
import dev.monochromatic.composeslints.screens.FocusRow
import dev.monochromatic.composeslints.screens.FocusRowState
import dev.monochromatic.composeslints.screens.RootKeyScope
import dev.monochromatic.composeslints.screens.RootKeyScopeState
import dev.monochromatic.composeslints.screens.TouchEvents
import dev.monochromatic.composeslints.screens.TouchEventsState
import dev.monochromatic.composeslints.screens.TouchLongPress
import dev.monochromatic.composeslints.screens.TouchLongPressState
// What: `JSONObject` reads Slint's measured bounds and snapshots from the committed measurement file.
// Why: every expected number and behavior comes from drawing the same example with slint-viewer 1.19.1.
//
// In TS you'd write (pseudocode):
// ```ts
// import { JSONObject } from 'json';
// ```
import org.json.JSONObject
// What: JUnit and Robolectric draw the generated Compose tree on the host JVM.
// Why: real Compose gestures, keys, semantics and layout produce the measured answers.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.File

// What: `focusTouchMeasurements()` loads the committed Slint capture for the five focus and touch examples.
// Why: expected bounds and testable property snapshots come from one slint-viewer run per example.
private fun focusTouchMeasurements(): JSONObject {
    // The checkout root Gradle passes to the test process.
    val root = File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))
    // The capture file written from slint-viewer 1.19.1 in the nested headless Wayland session.
    val file = File(root, "package/compose-from-slint/compose-support/fixtures/slint_focus_touch_examples_measurements.json")
    return JSONObject(file.readText())
}

// What: `class GeneratedFocusAndTouchTest` holds the drawn and behavioral checks for the focus and touch examples.
// Why: a listener tabs, activates, right-clicks, holds, wheels, hovers and hears the same answers as in Slint.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h400dp-mdpi")
class GeneratedFocusAndTouchTest {
    // What: `composeTestRule` hosts one generated window per case.
    // Why: the rule draws it and gives the test real gestures, keys, clock and semantics.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `assertPlace(tag, fixture, name)` compares one drawn node's bounds with Slint's numbers.
    // Why: Slint's element tree is the source of each place and size in logical pixels.
    private fun assertPlace(
        tag: String,
        fixture: JSONObject,
        name: String,
        firstOnly: Boolean = false,
        checkSize: Boolean = true,
    ) {
        // Slint's measured bounds for this named element.
        val expected = fixture.getJSONObject("elements").getJSONObject(name)
        // Device pixels per dp at the test's mdpi density.
        val density = composeTestRule.density.density
        // The drawn node's bounds in window pixels; repeated row ids use their first visible row.
        val node = if (firstOnly) {
            composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)[0].fetchSemanticsNode()
        } else {
            composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
        }
        val bounds = node.boundsInRoot
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5f
        assertEquals("$name x", expected.getDouble("x"), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y", expected.getDouble("y"), (bounds.top / density).toDouble(), tolerance.toDouble())
        if (checkSize) {
            assertEquals("$name width", expected.getDouble("width"), (bounds.width / density).toDouble(), tolerance.toDouble())
            assertEquals("$name height", expected.getDouble("height"), (bounds.height / density).toDouble(), tolerance.toDouble())
        }
    }

    // What: `assertPlaceNode(node, fixture, name)` compares one drawn node's bounds with Slint's element bounds.
    // Why: a list without a test tag still names its node by its authored accessible label.
    private fun assertPlaceNode(
        node: androidx.compose.ui.semantics.SemanticsNode,
        fixture: JSONObject,
        name: String,
    ) {
        // Slint's measured bounds for this named element.
        val expected = fixture.getJSONObject("elements").getJSONObject(name)
        // Device pixels per dp at the test's mdpi density.
        val density = composeTestRule.density.density
        // The drawn node's bounds in window pixels.
        val bounds = node.boundsInRoot
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5f
        assertEquals("$name x", expected.getDouble("x"), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y", expected.getDouble("y"), (bounds.top / density).toDouble(), tolerance.toDouble())
        assertEquals("$name width", expected.getDouble("width"), (bounds.width / density).toDouble(), tolerance.toDouble())
        assertEquals("$name height", expected.getDouble("height"), (bounds.height / density).toDouble(), tolerance.toDouble())
    }

    // What: `snapshot(fixture, name)` returns Slint's measured testable properties after one step.
    // Why: each interaction is held against Slint's own answer after the same step.
    private fun snapshot(
        fixture: JSONObject,
        name: String,
    ): JSONObject = fixture.getJSONObject("snapshots").getJSONObject(name)

    // What: `assertInt`, `assertBool` and `assertText` compare one generated property with Slint's value.
    // Why: one small assertion per type keeps failure messages naming the snapshot and field.
    private fun assertInt(
        snapshot: JSONObject,
        field: String,
        actual: Int,
    ) {
        assertEquals(field, snapshot.getInt(field), actual)
    }

    // Compare a boolean snapshot field with the generated property.
    private fun assertBool(
        snapshot: JSONObject,
        field: String,
        actual: Boolean,
    ) {
        assertEquals(field, snapshot.getBoolean(field), actual)
    }

    // Compare a textual snapshot field with the generated property.
    private fun assertText(
        snapshot: JSONObject,
        field: String,
        actual: String,
    ) {
        assertEquals(field, snapshot.getString(field), actual)
    }

    // What: `assertLength` compares one measured logical length with Slint's number.
    // Why: pointer coordinates and scroll offsets are lengths with whole-pixel rounding.
    private fun assertLength(
        snapshot: JSONObject,
        field: String,
        actual: Float,
    ) {
        assertEquals(field, snapshot.getDouble(field), actual.toDouble(), 1.5)
    }

    // What: `focusRowMatchesSlintTabOrderAndForwarding` walks the generated row with real keys and clicks.
    // Why: Tab order across components, clear-focus, programmatic focus and forward-focus must match Slint.
    @Test
    fun focusRowMatchesSlintTabOrderAndForwarding() {
        // Slint's capture of the FocusRow example.
        val fixture = focusTouchMeasurements().getJSONObject("focus_row.slint")
        // The generated window state whose properties the handlers update.
        val state = FocusRowState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                FocusRow(state)
            }
        }
        composeTestRule.waitForIdle()
        // Every named element keeps the place Slint measured.
        for (tag in listOf("alpha", "beta", "gamma", "panel", "clear-hit", "beta-hit", "gamma-hit", "panel-hit")) {
            assertPlace(tag, fixture, tag)
        }
        // The init callback focused Alpha; Slint reports the same owner and unchanged counters.
        val initial = snapshot(fixture, "initial")
        assertText(initial, "owner", state.owner.value)
        assertInt(initial, "chosen-count", state.chosenCount.value)
        assertInt(initial, "accepted", state.accepted.value)
        assertInt(initial, "changes", state.changes.value)
        // TalkBack hears Alpha as a button named Alpha and its default action runs the activation.
        val alphaButton = composeTestRule.onNodeWithContentDescription("Alpha")
        alphaButton.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        // A click on clear-hit clears the focused Alpha scope, leaving no owner.
        composeTestRule.onNodeWithTag("clear-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterClear = snapshot(fixture, "after_clear_click")
        println("DEBUG focusRow afterClear owner=${state.owner.value} changes=${state.changes.value} log=${state.log.value}")
        assertText(afterClear, "owner", state.owner.value)
        assertInt(afterClear, "changes", state.changes.value)
        assertTrue("clear-focus logs the loss", state.log.value.endsWith("L(alpha:programmatic);"))
        // A click on beta-hit focuses Beta through the handler's programmatic focus call.
        composeTestRule.onNodeWithTag("beta-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterBeta = snapshot(fixture, "after_beta_click")
        assertText(afterBeta, "owner", state.owner.value)
        assertText(afterBeta, "last-reason", state.lastReason.value)
        assertInt(afterBeta, "changes", state.changes.value)
        assertTrue("Beta gains focus programmatically", state.log.value.endsWith("G(beta:programmatic);"))
        // Tab walks from Beta to Gamma in declaration order, across the component instances.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        val afterTab = snapshot(fixture, "after_tab")
        assertText(afterTab, "owner", state.owner.value)
        assertText(afterTab, "last-reason", state.lastReason.value)
        assertInt(afterTab, "changes", state.changes.value)
        assertTrue("Tab logs Beta losing and Gamma gaining", state.log.value.endsWith("L(beta:tab);G(gamma:tab);"))
        // Shift+Tab walks back from Gamma to Beta, as Slint's Backtab does.
        composeTestRule.onRoot().performKeyInput {
            withKeyDown(Key.ShiftLeft) {
                pressKey(Key.Tab)
            }
        }
        composeTestRule.waitForIdle()
        val afterBacktab = snapshot(fixture, "after_backtab")
        assertText(afterBacktab, "owner", state.owner.value)
        assertText(afterBacktab, "last-reason", state.lastReason.value)
        assertInt(afterBacktab, "changes", state.changes.value)
        assertTrue("Shift+Tab logs Gamma losing and Beta gaining", state.log.value.endsWith("L(gamma:tab);G(beta:tab);"))
        // The function focus-gamma moves focus to Gamma from a handler.
        composeTestRule.onNodeWithTag("gamma-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterGamma = snapshot(fixture, "after_gamma_click")
        assertText(afterGamma, "owner", state.owner.value)
        assertText(afterGamma, "last-reason", state.lastReason.value)
        assertInt(afterGamma, "changes", state.changes.value)
        // The component with forward-focus sends panel.focus() to its inner stop.
        composeTestRule.onNodeWithTag("panel-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterPanel = snapshot(fixture, "after_panel_click")
        assertText(afterPanel, "owner", state.owner.value)
        assertText(afterPanel, "last-reason", state.lastReason.value)
        assertInt(afterPanel, "changes", state.changes.value)
        // Return activates the focused panel stop, raising chosen-count to Slint's value.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Enter)
        }
        composeTestRule.waitForIdle()
        val afterReturn = snapshot(fixture, "after_return")
        assertInt(afterReturn, "chosen-count", state.chosenCount.value)
        assertInt(afterReturn, "changes", state.changes.value)
    }

    // What: `focusRowSpeaksAndActivatesFromTalkBack` checks the screen-reader default action on a stop.
    // Why: a listener using TalkBack activates the same stop that Enter activates.
    @Test
    fun focusRowSpeaksAndActivatesFromTalkBack() {
        // The generated window state.
        val state = FocusRowState()
        // The stop name the chosen callback reports.
        val chosen = ArrayList<String>()
        state.chosen.f = { name -> chosen.add(name) }
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                FocusRow(state)
            }
        }
        composeTestRule.waitForIdle()
        // The spoken Alpha button runs its written default action through TalkBack.
        val alpha = composeTestRule.onNodeWithContentDescription("Alpha")
        alpha.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        alpha.performSemanticsAction(SemanticsActions.OnClick) { onClick -> check(onClick()) }
        composeTestRule.waitForIdle()
        assertEquals(1, state.chosenCount.value)
        // The chosen callback also reported the stop name.
        assertEquals(listOf("Alpha"), chosen)
    }

    // What: `focusListMovesItsRingAndOpensWithTheKeyboard` drives the list with arrows and Enter.
    // Why: the ringed row, its screen-reader group and the opened line must follow Slint's answers.
    @Test
    fun focusListMovesItsRingAndOpensWithTheKeyboard() {
        // Slint's capture of the FocusList example.
        val fixture = focusTouchMeasurements().getJSONObject("focus_list.slint")
        // The generated list state whose ring, opened flag and count the test reads.
        val state = FocusListState()
        // The row names the opened callback receives.
        val openedRows = ArrayList<String>()
        state.openedRow.f = { label -> openedRows.add(label) }
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                FocusList(state)
            }
        }
        composeTestRule.waitForIdle()
        // The focus scope filling the window and the first row's line keep Slint's places.
        assertPlace("list-stop", fixture, "list-stop")
        assertPlace("row-label", fixture, "row-label", firstOnly = true, checkSize = false)
        // The list speaks its label and row count to TalkBack; the rows speak their names and places.
        val listNode = composeTestRule.onNodeWithContentDescription("Ladder rows").fetchSemanticsNode()
        val collection = listNode.config.getOrNull(SemanticsProperties.CollectionInfo)
        assertTrue("list count reaches TalkBack", collection != null && collection.rowCount == 3)
        val firstRow = composeTestRule.onNodeWithContentDescription("Amber Ferry").fetchSemanticsNode()
        val firstPlace = firstRow.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertTrue("first row is item zero", firstPlace != null && firstPlace.rowIndex == 0)
        // The ringed row's conditional focus scope speaks its group at the first row's place.
        val ringZero = composeTestRule.onNodeWithContentDescription("Ring Amber Ferry")
        ringZero.assertExists()
        val ringZeroBounds = ringZero.fetchSemanticsNode().boundsInRoot
        assertEquals(0f, ringZeroBounds.top / composeTestRule.density.density, 1.5f)
        // Initial snapshot: ring zero, closed, no keys accepted yet.
        val initial = snapshot(fixture, "initial")
        assertInt(initial, "ring", state.ring.value)
        assertBool(initial, "opened", state.opened.value)
        assertInt(initial, "accepted", state.accepted.value)
        // Down moves the ring to the second row and the ring group moves with it.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.DirectionDown)
        }
        composeTestRule.waitForIdle()
        val afterDown = snapshot(fixture, "after_down")
        assertInt(afterDown, "ring", state.ring.value)
        assertInt(afterDown, "accepted", state.accepted.value)
        val ringOne = composeTestRule.onNodeWithContentDescription("Ring Birch Lantern")
        ringOne.assertExists()
        assertEquals(48f, ringOne.fetchSemanticsNode().boundsInRoot.top / composeTestRule.density.density, 1.5f)
        // Down again reaches the last row.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.DirectionDown)
        }
        composeTestRule.waitForIdle()
        assertInt(snapshot(fixture, "after_down_again"), "ring", state.ring.value)
        assertInt(snapshot(fixture, "after_down_again"), "accepted", state.accepted.value)
        // Up returns to the middle row.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.DirectionUp)
        }
        composeTestRule.waitForIdle()
        assertInt(snapshot(fixture, "after_up"), "ring", state.ring.value)
        assertInt(snapshot(fixture, "after_up"), "accepted", state.accepted.value)
        // Enter opens the ringed row and reports its name.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Enter)
        }
        composeTestRule.waitForIdle()
        val afterEnter = snapshot(fixture, "after_enter")
        assertInt(afterEnter, "ring", state.ring.value)
        assertInt(afterEnter, "accepted", state.accepted.value)
        assertBool(afterEnter, "opened", state.opened.value)
        assertTrue("open logs the ringed row", state.log.value.endsWith("open:Birch Lantern;"))
        assertEquals(listOf("Birch Lantern"), openedRows)
    }

    // What: `rootKeyScopeHearsShortcutsAndClearsFocus` replays the capture handler and clear-focus.
    // Why: the root scope hears Ctrl+F before normal delivery, keeps key modifiers, and its if scope takes Tab.
    @Test
    fun rootKeyScopeHearsShortcutsAndClearsFocus() {
        // Slint's capture of the RootKeyScope example.
        val fixture = focusTouchMeasurements().getJSONObject("root_key_scope.slint")
        // The generated window state with the counters and owner name.
        val state = RootKeyScopeState()
        // Actually record the callback the shortcut invokes.
        val saves = ArrayList<String>()
        state.save.f = { text -> saves.add(text) }
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                RootKeyScope(state)
            }
        }
        composeTestRule.waitForIdle()
        // Every named element keeps Slint's measured bounds.
        for (tag in listOf("root-scope", "open-hit", "release-hit", "focus-root-hit")) {
            assertPlace(tag, fixture, tag)
        }
        // The init callback focused the root scope.
        assertEquals("root", state.owner.value)
        // Ctrl+F reaches the capture handler with the text, control modifier and no repeat.
        composeTestRule.onRoot().performKeyInput {
            withKeyDown(Key.CtrlLeft) {
                pressKey(Key.F)
            }
        }
        composeTestRule.waitForIdle()
        val afterCtrlF = snapshot(fixture, "after_ctrl_f")
        assertInt(afterCtrlF, "saves", state.saves.value)
        assertInt(afterCtrlF, "releases", state.releases.value)
        assertInt(afterCtrlF, "repeats", state.repeats.value)
        assertText(afterCtrlF, "owner", state.owner.value)
        assertTrue("Ctrl+F reaches the capture handler", state.log.value.endsWith("ctrl-f;"))
        assertEquals(listOf("ctrl-f"), saves)
        // Escape reaches the normal key handler and logs the release in the capture handler.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Escape)
        }
        composeTestRule.waitForIdle()
        val afterEscape = snapshot(fixture, "after_escape")
        assertInt(afterEscape, "escapes", state.escapes.value)
        assertTrue("Escape logs its release", state.log.value.endsWith("esc-up;"))
        // Clear focus clears the root scope that holds the keyboard.
        composeTestRule.onNodeWithTag("release-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterClear = snapshot(fixture, "after_clear_click")
        println("DEBUG rootKey afterClear owner=${state.owner.value} log=${state.log.value} row0=${composeTestRule.onNodeWithContentDescription("Row stop 0").fetchSemanticsNode().boundsInRoot}")
        assertText(afterClear, "owner", state.owner.value)
        assertTrue("clear-focus logs the root loss", state.log.value.endsWith("L(root);"))
        // The handler focus call takes the keyboard back programmatically.
        composeTestRule.onNodeWithTag("focus-root-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterFocusRoot = snapshot(fixture, "after_focus_root_click")
        assertText(afterFocusRoot, "owner", state.owner.value)
        assertTrue("the handler focuses the root", state.log.value.endsWith("L(root);G(root);"))
        // Opening the if row adds the inner focus scope; Tab walks into it.
        composeTestRule.onNodeWithTag("open-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        val afterOpen = snapshot(fixture, "after_open_click")
        assertBool(afterOpen, "child-open", state.childOpen.value)
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        val afterTab = snapshot(fixture, "after_tab")
        assertText(afterTab, "owner", state.owner.value)
        assertTrue("Tab enters the scope inside the if", state.log.value.endsWith("L(root);G(inner);"))
        // The inner scope consumes the g key.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.G)
        }
        composeTestRule.waitForIdle()
        val afterG = snapshot(fixture, "after_inner_g")
        assertText(afterG, "owner", state.owner.value)
        assertTrue("the inner scope handles g", state.log.value.endsWith("inner-g;"))
        // Tab walks the two repeated row scopes in model order after the if branch.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        val afterRow0 = snapshot(fixture, "after_tab_row0")
        assertText(afterRow0, "owner", state.owner.value)
        assertTrue("the first repeated row takes focus", state.log.value.endsWith("inner-g;G(row0);"))
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        val afterRow1 = snapshot(fixture, "after_tab_row1")
        assertText(afterRow1, "owner", state.owner.value)
        assertTrue("the second repeated row follows in model order", state.log.value.endsWith("G(row0);L(row0);G(row1);"))
    }

    // What: `touchEventsReplayClicksHoverWheelAndCoordinates` drives the probe and the list row.
    // Why: pointer events, moved, scroll-event, press coordinates, hover flips and window place must match Slint.
    @Test
    fun touchEventsReplayClicksHoverWheelAndCoordinates() {
        // Slint's capture of the TouchEvents example.
        val fixture = focusTouchMeasurements().getJSONObject("touch_events.slint")
        // The generated touch state with its counters and coordinates.
        val state = TouchEventsState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                TouchEvents(state)
            }
        }
        composeTestRule.waitForIdle()
        // The list speaks its label and keeps Slint's measured bounds.
        val listNode = composeTestRule.onNodeWithContentDescription("Wheel rows").fetchSemanticsNode()
        assertPlaceNode(listNode, fixture, "rows-view")
        // The probe box and both touch areas keep Slint's measured bounds.
        for (tag in listOf("probe", "probe-touch")) {
            assertPlace(tag, fixture, tag)
        }
        assertPlace("row-touch", fixture, "row-touch", firstOnly = true)
        // The rows speak as list items with their names and places, and the probe as a button.
        val probe = composeTestRule.onNodeWithContentDescription("Pointer probe")
        probe.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        val firstRow = composeTestRule.onNodeWithContentDescription("Alder").fetchSemanticsNode()
        val rowPlace = firstRow.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertTrue("first row is item zero", rowPlace != null && rowPlace.rowIndex == 0)
        // Hovering the probe sets has-hover and logs the first hover.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
        }
        composeTestRule.waitForIdle()
        val afterHover = snapshot(fixture, "after_hover")
        assertBool(afterHover, "probe-hover", state.probeHover.value)
        assertBool(afterHover, "hover-seen", state.hoverSeen.value)
        // Moving the pointer away clears hover.
        composeTestRule.onRoot().performMouseInput {
            moveTo(Offset(230f, 90f))
        }
        composeTestRule.waitForIdle()
        val afterAway = snapshot(fixture, "after_move_away")
        assertBool(afterAway, "probe-hover", state.probeHover.value)
        assertBool(afterAway, "hover-seen", state.hoverSeen.value)
        // A left click reports down and up, sets the pointer coordinates and fires clicked.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            press()
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            release()
        }
        composeTestRule.waitForIdle()
        val afterClick = snapshot(fixture, "after_probe_click")
        assertInt(afterClick, "downs", state.downs.value)
        assertInt(afterClick, "ups", state.ups.value)
        assertInt(afterClick, "probe-clicks", state.probeClicks.value)
        assertBool(afterClick, "pressed-seen", state.pressedSeen.value)
        assertBool(afterClick, "probe-pressed", state.probePressed.value)
        assertLength(afterClick, "probe-x", state.probeX.value)
        assertLength(afterClick, "probe-y", state.probeY.value)
        assertLength(afterClick, "probe-press-x", state.probePressX.value)
        assertLength(afterClick, "probe-press-y", state.probePressY.value)
        assertLength(afterClick, "probe-abs-y", state.probeAbsY.value)
        // A right press reports its button and never increments the click count.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            press(MouseButton.Secondary)
            release(MouseButton.Secondary)
        }
        composeTestRule.waitForIdle()
        val afterRight = snapshot(fixture, "after_probe_right")
        assertInt(afterRight, "downs", state.downs.value)
        assertInt(afterRight, "ups", state.ups.value)
        assertInt(afterRight, "right-downs", state.rightDowns.value)
        assertInt(afterRight, "probe-clicks", state.probeClicks.value)
        // A wheel over the probe reaches scroll-event and is rejected, so nothing scrolls.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            scroll(50f)
        }
        composeTestRule.waitForIdle()
        val afterWheelProbe = snapshot(fixture, "after_wheel_probe")
        assertInt(afterWheelProbe, "probe-scrolls", state.probeScrolls.value)
        assertInt(afterWheelProbe, "scroll-accepted", state.scrollAccepted.value)
        assertLength(afterWheelProbe, "wheel-dy", state.wheelDy.value)
        assertLength(afterWheelProbe, "list-top", state.listTop.value)
        // A wheel over the first list row is rejected there and scrolls the list by Slint's distance.
        composeTestRule.onAllNodesWithTag("row-touch", useUnmergedTree = true)[0].performMouseInput {
            moveTo(center)
            scroll(50f)
        }
        composeTestRule.waitForIdle()
        val afterWheelRow = snapshot(fixture, "after_wheel_row")
        assertInt(afterWheelRow, "row-scrolls", state.rowScrolls.value)
        assertLength(afterWheelRow, "wheel-dy", state.wheelDy.value)
        assertLength(afterWheelRow, "list-top", state.listTop.value)
    }

    // What: `touchEventsAcceptWheelStopsScroll` sets the accepted-wheel case and checks the parent stays still.
    // Why: scroll-event's accepted answer must consume the wheel before the list scrolls.
    @Test
    fun touchEventsAcceptWheelStopsScroll() {
        // The generated touch state whose accept-wheel property selects the answer.
        val state = TouchEventsState()
        // Ask the example's scroll event to accept the wheel.
        state.acceptWheel.set(true)
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                TouchEvents(state)
            }
        }
        composeTestRule.waitForIdle()
        // The same 50 px wheel over the probe is accepted.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            scroll(50f)
        }
        composeTestRule.waitForIdle()
        assertEquals(1, state.probeScrolls.value)
        assertEquals(1, state.scrollAccepted.value)
        assertEquals(0f, state.listTop.value, 0.5f)
    }

    // What: `touchLongPressOpensMenuAndReleasePlaysNothing` holds the row timer past its interval.
    // Why: a long press opens the menu once, its release plays no row, and a right press opens at once.
    @Test
    fun touchLongPressOpensMenuAndReleasePlaysNothing() {
        // Slint's capture of the TouchLongPress example.
        val fixture = focusTouchMeasurements().getJSONObject("touch_long_press.slint")
        // The generated long-press state with the timer's menu and counters.
        val state = TouchLongPressState()
        // Drive the timer from the manual Compose frame clock.
        composeTestRule.mainClock.autoAdvance = false
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                TouchLongPress(state)
            }
        }
        composeTestRule.waitForIdle()
        // The row keeps Slint's measured bounds.
        assertPlace("row-touch", fixture, "row-touch")
        // Initial snapshot: no menu, no opens and no plays.
        val initial = snapshot(fixture, "initial")
        assertInt(initial, "plays", state.plays.value)
        assertInt(initial, "opens", state.opens.value)
        assertBool(initial, "suppress", state.suppress.value)
        // Press and hold: before 400 ms nothing opens, past 400 ms the menu opens and suppress is set.
        composeTestRule.onNodeWithTag("row-touch", useUnmergedTree = true).performTouchInput {
            down(center)
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(300L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        assertEquals(0, state.opens.value)
        composeTestRule.mainClock.advanceTimeBy(200L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        // Release after the menu opened must not play the row.
        composeTestRule.onNodeWithTag("row-touch", useUnmergedTree = true).performTouchInput {
            up()
        }
        composeTestRule.mainClock.advanceTimeBy(0L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        val afterLongPress = snapshot(fixture, "after_long_press")
        assertText(afterLongPress, "menu", state.menu.value)
        assertInt(afterLongPress, "opens", state.opens.value)
        assertInt(afterLongPress, "plays", state.plays.value)
        assertBool(afterLongPress, "suppress", state.suppress.value)
        // A normal click after that plays the row and clears the menu.
        composeTestRule.onNodeWithTag("row-touch", useUnmergedTree = true).performTouchInput {
            down(center)
            up()
        }
        composeTestRule.mainClock.advanceTimeBy(0L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        val afterClick = snapshot(fixture, "after_click")
        assertText(afterClick, "menu", state.menu.value)
        assertInt(afterClick, "plays", state.plays.value)
        assertInt(afterClick, "opens", state.opens.value)
        assertBool(afterClick, "suppress", state.suppress.value)
        // A right press opens the menu at once and its release plays nothing.
        composeTestRule.onNodeWithTag("row-touch", useUnmergedTree = true).performMouseInput {
            press(MouseButton.Secondary)
            release(MouseButton.Secondary)
        }
        composeTestRule.mainClock.advanceTimeBy(0L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        val afterRight = snapshot(fixture, "after_right_click")
        assertText(afterRight, "menu", state.menu.value)
        assertInt(afterRight, "opens", state.opens.value)
        assertInt(afterRight, "plays", state.plays.value)
        assertBool(afterRight, "suppress", state.suppress.value)
    }

    // What: `focusAndTouchHoldAt200PercentTextAndRightToLeft` draws the screens on a larger-text RTL device.
    // Why: physical places and declaration-order focus stay the same, and the controls still answer there.
    @Test
    fun focusAndTouchHoldAt200PercentTextAndRightToLeft() {
        // Slint's capture of the FocusRow example.
        val rowFixture = focusTouchMeasurements().getJSONObject("focus_row.slint")
        // The generated focus row state.
        val rowState = FocusRowState()
        // The generated touch state.
        val touchState = TouchEventsState()
        // Draw both screens with doubled text and a right-to-left reading direction.
        composeTestRule.setContent {
            // The current device density before text scaling.
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                MaterialTheme {
                    FocusRow(rowState)
                    TouchEvents(touchState)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The stops keep Slint's physical places and sizes at the larger text size.
        assertPlace("alpha", rowFixture, "alpha")
        assertPlace("beta", rowFixture, "beta")
        // Tab still walks declaration order from Alpha to Beta on the mirrored device.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        assertEquals("beta", rowState.owner.value)
        assertTrue("Tab logs Beta gaining", rowState.log.value.endsWith("L(alpha:tab);G(beta:tab);"))
        // The probe's authored box keeps its physical place and its pointer click still counts.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performMouseInput {
            moveTo(center)
            press()
            release()
        }
        composeTestRule.waitForIdle()
        assertEquals(1, touchState.probeClicks.value)
        assertEquals(120f, touchState.probeX.value, 1.5f)
        assertEquals(40f, touchState.probeY.value, 1.5f)
    }
}
