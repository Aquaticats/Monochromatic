package dev.monochromatic.composeslints

// What: `import androidx.compose.material3.MaterialTheme` wraps the generated screen in the app's Material theme.
// Why: the generated screen uses Material 3 colours and typography like the player.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `import androidx.compose.runtime.CompositionLocalProvider` supplies the density and reading direction to one case.
// Why: the semantics must hold at 200 percent text and from right to left as on a phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` read the device density and direction.
// Why: the right-to-left and large-text case overrides them inside this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection

// What: `import androidx.compose.ui.semantics` names the Compose semantics keys the test reads.
// Why: TalkBack receives roles, descriptions, states, lists, ranges and actions through these keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CollectionInfo, ContentDescription, CustomAccessibilityAction, ProgressBarRangeInfo, Role, SemanticsActions, SemanticsProperties, ToggleableState, getOrNull, liveRegion } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.state.ToggleableState

// What: `import androidx.compose.ui.text.TextRange` names a caret or selection in the field's text.
// Why: the adopted field keeps a caret a listener places by moving the selection.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextRange } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextRange

// What: `import androidx.compose.ui.unit.Density` and `LayoutDirection` build the large-text right-to-left device.
// Why: the case draws the same screen at double font scale and mirrored layout direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What: `import androidx.compose.ui.test.*` brings the rule, finders and actions that drive the drawn screen.
// Why: the test clicks buttons, expands a folder trigger and invokes the slider's TalkBack actions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithText, performClick, performSemanticsAction } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTextReplacement

// What: `import dev.monochromatic.composeslints.screens.AccessibilitySample` imports the generated screen and its state.
// Why: the test renders the exact Kotlin the generator wrote from `accessibility.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AccessibilitySample, AccessibilitySampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.AccessibilitySample
import dev.monochromatic.composeslints.screens.AccessibilitySampleState

// What: `import org.junit.*` brings the assertions, the rule field and the test annotations.
// Why: each case checks one part of what a screen reader hears from the drawn screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class AccessibilitySemanticsTest` holds the Robolectric cases for the generated accessibility semantics.
// Why: a screen reader must hear each role, state, list place, range, action and live region the `.slint` file names,
// and a click must run the written action.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('Accessibility semantics', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class AccessibilitySemanticsTest {
    // What: `composeTestRule` hosts the generated screen in an empty activity.
    // Why: the Compose test rule draws the screen and exposes every node's semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `show()` draws `AccessibilitySample` with a fresh state and waits for idle.
    // Why: every case starts from the same written values and reads the real rendered tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function show(): AccessibilitySampleState { const state = new AccessibilitySampleState(); rule.setContent(() => <AccessibilitySample state={state} />); rule.waitForIdle(); return state; }
    // ```
    private fun show(): AccessibilitySampleState {
        // The generated state the test drives and reads.
        val state = AccessibilitySampleState()
        // Draw the generated screen.
        composeTestRule.setContent {
            MaterialTheme {
                AccessibilitySample(state)
            }
        }
        // Wait for the first composition and layout to settle.
        composeTestRule.waitForIdle()
        // Hand the state to the test.
        return state
    }

    // What: `nodeWithLabel(label)` finds one drawn node by its spoken name.
    // Why: the labels in the invented `.slint` file are unique, so one finder names each control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function nodeWithLabel(label: string) { return composeTestRule.onNodeWithContentDescription(label); }
    // ```
    private fun nodeWithLabel(label: String): SemanticsNode {
        // Find the node carrying the label and read its semantics.
        return composeTestRule.onNodeWithContentDescription(label).fetchSemanticsNode()
    }

    // What: `buttonSpeaksItsNameDescriptionAndRunsItsAction` checks the plain button case.
    // Why: TalkBack gets the role, the name once, its description, and a click that runs the written callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('button speaks its role, name, description and action', () => { ... });
    // ```
    @Test
    fun buttonSpeaksItsNameDescriptionAndRunsItsAction() {
        // The generated state.
        val state = show()
        // How many times the button's callback ran.
        var opened = 0
        // Install the callback in the generated state.
        state.opened.f = { opened += 1 }
        // The spoken button node.
        val button = nodeWithLabel("Open folder")
        // The role is a button.
        assertEquals(Role.Button, button.config.getOrNull(SemanticsProperties.Role))
        // The explanation follows the name, each once; as a state TalkBack would say it before the name.
        assertEquals(
            listOf("Open folder", "Shows the chosen folder"),
            button.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertNull(button.config.getOrNull(SemanticsProperties.StateDescription))
        // A real click runs the authored click handler.
        composeTestRule.onNodeWithContentDescription("Open folder").performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, opened)
        // TalkBack's default action runs the same written action.
        assertTrue(button.config.contains(SemanticsActions.OnClick))
        composeTestRule.onNodeWithContentDescription("Open folder")
            .performSemanticsAction(SemanticsActions.OnClick) { onClick -> check(onClick()) }
        composeTestRule.waitForIdle()
        assertEquals(2, opened)
    }

    // What: `switchAndRadioButtonsSpeakTheirCheckedState` checks checkable controls.
    // Why: TalkBack gets the switch and radio roles and reads on or off from the written checked binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('switch and radio buttons speak their checked state', () => { ... });
    // ```
    @Test
    fun switchAndRadioButtonsSpeakTheirCheckedState() {
        // The generated state.
        val state = show()
        // The switch node.
        val switch = nodeWithLabel("Play on select")
        // The switch role is a switch.
        assertEquals(Role.Switch, switch.config.getOrNull(SemanticsProperties.Role))
        // A switch keeps its supporting text beside its name so its On or Off state stays the state.
        assertEquals(
            listOf("Play on select", "Starts the chosen song"),
            switch.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertNull(switch.config.getOrNull(SemanticsProperties.StateDescription))
        // It starts off.
        assertEquals(
            ToggleableState.Off,
            switch.config.getOrNull(SemanticsProperties.ToggleableState),
        )
        // Tapping it flips the written property.
        composeTestRule.onNodeWithContentDescription("Play on select").performClick()
        composeTestRule.waitForIdle()
        assertTrue(state.playOnSelect.value)
        // Its checked state now reads on.
        assertEquals(
            ToggleableState.On,
            nodeWithLabel("Play on select").config.getOrNull(SemanticsProperties.ToggleableState),
        )
        // A radio button reports selected or not selected, never checked or not checked.
        val repeat = nodeWithLabel("Repeat")
        assertEquals(Role.RadioButton, repeat.config.getOrNull(SemanticsProperties.Role))
        assertEquals(true, repeat.config.getOrNull(SemanticsProperties.Selected))
        assertNull(repeat.config.getOrNull(SemanticsProperties.ToggleableState))
        val shuffle = nodeWithLabel("Shuffle all")
        assertEquals(Role.RadioButton, shuffle.config.getOrNull(SemanticsProperties.Role))
        assertEquals(false, shuffle.config.getOrNull(SemanticsProperties.Selected))
        assertNull(shuffle.config.getOrNull(SemanticsProperties.ToggleableState))
        // Selecting the other radio button changes both selected states.
        composeTestRule.onNodeWithContentDescription("Shuffle all").performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, state.modeIndex.value)
        assertEquals(false, nodeWithLabel("Repeat").config.getOrNull(SemanticsProperties.Selected))
        assertEquals(true, nodeWithLabel("Shuffle all").config.getOrNull(SemanticsProperties.Selected))
    }

    // What: `listAnnouncesItsCountAndEachRowItsPlaceAndSelection` checks list and list-item semantics.
    // Why: a screen reader says how many folders there are and where each row sits, and a row says its name and state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('list announces its count and each row its place and selection', () => { ... });
    // ```
    @Test
    fun listAnnouncesItsCountAndEachRowItsPlaceAndSelection() {
        // The generated state.
        val state = show()
        // Counts the rows the callback is fired for.
        var picked = -1
        // Install the row callback.
        state.rowPicked.f = { picked = it }
        // The list container.
        val list = nodeWithLabel("Folders")
        // The list has no Compose role, only its collection count, and offers no click.
        assertNull(list.config.getOrNull(SemanticsProperties.Role))
        assertEquals(CollectionInfo(2, 1), list.config.getOrNull(SemanticsProperties.CollectionInfo))
        assertFalse(list.config.contains(SemanticsActions.OnClick))
        // The selected row carries its folder name and its description separately.
        val selectedRow = nodeWithLabel("Beta")
        assertEquals(
            listOf("Beta"),
            selectedRow.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertEquals("Current folder", selectedRow.config.getOrNull(SemanticsProperties.StateDescription))
        assertEquals(Role.Button, selectedRow.config.getOrNull(SemanticsProperties.Role))
        // Its place in the list and the whole count reach TalkBack.
        val item = selectedRow.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals(1, item?.rowIndex ?: -1)
        assertEquals(1, item?.rowSpan ?: -1)
        assertEquals(0, item?.columnIndex ?: -1)
        assertEquals(1, item?.columnSpan ?: -1)
        // It says it is selected, not checked.
        assertEquals(true, selectedRow.config.getOrNull(SemanticsProperties.Selected))
        assertNull(selectedRow.config.getOrNull(SemanticsProperties.ToggleableState))
        // The first row is not selected and has no state description.
        assertEquals(false, nodeWithLabel("Alpha").config.getOrNull(SemanticsProperties.Selected))
        assertNull(nodeWithLabel("Alpha").config.getOrNull(SemanticsProperties.StateDescription))
        // The first row is at place zero.
        val first = nodeWithLabel("Alpha").config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals(0, first?.rowIndex ?: -1)
        assertEquals(1, first?.rowSpan ?: -1)
        assertEquals(0, first?.columnIndex ?: -1)
        assertEquals(1, first?.columnSpan ?: -1)
        // A tap runs the row's written action.
        composeTestRule.onNodeWithContentDescription("Alpha").performClick()
        composeTestRule.waitForIdle()
        assertEquals(0, picked)
        // The radio group says its item count and is a selectable group, with no click of its own.
        val group = nodeWithLabel("Play order")
        assertNull(group.config.getOrNull(SemanticsProperties.Role))
        assertEquals(CollectionInfo(2, 1), group.config.getOrNull(SemanticsProperties.CollectionInfo))
        assertTrue(group.config.contains(SemanticsProperties.SelectableGroup))
        assertFalse(group.config.contains(SemanticsActions.OnClick))
    }

    // What: `sliderAndSpinboxSpeakRangeStateAndActions` checks the value controls and their actions.
    // Why: TalkBack gets the range, the spoken value, the set-value action and the increase and decrease actions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('slider and spinbox speak range, state and actions', () => { ... });
    // ```
    @Test
    fun sliderAndSpinboxSpeakRangeStateAndActions() {
        // The generated state.
        val state = show()
        // The value the set-value action passed to the callback.
        var setValue = ""
        // The step the increase or decrease action passed to the callback.
        var stepped = 0
        // Record the set-value action's argument.
        state.valueSet.f = { setValue = it }
        // Record the step action's argument.
        state.stepped.f = { stepped = it }
        // The volume slider has no Compose role and offers no click.
        val slider = nodeWithLabel("Volume")
        assertNull(slider.config.getOrNull(SemanticsProperties.Role))
        assertFalse(slider.config.contains(SemanticsActions.OnClick))
        // The name stands alone: a slider's description is what it says about its place, as "1:06 of 4:35" is, and the
        // number it stands for reaches the screen reader with the range.
        assertEquals(listOf("Volume"), slider.config.getOrNull(SemanticsProperties.ContentDescription))
        assertEquals("Speaker level", slider.config.getOrNull(SemanticsProperties.StateDescription))
        // The range and step size reach the screen reader.
        val range = slider.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)
        assertEquals(25f, range?.current ?: Float.NaN)
        assertEquals(0f..100f, range?.range)
        assertEquals(19, range?.steps ?: -1)
        // The set-value action passes the requested value as text.
        composeTestRule.onNodeWithContentDescription("Volume").performSemanticsAction(SemanticsActions.SetProgress) { setProgress ->
            check(setProgress(40f))
        }
        composeTestRule.waitForIdle()
        assertEquals("40", setValue)
        // The increase and decrease actions are custom actions a screen reader can run.
        val custom = slotActions(nodeWithLabel("Volume"))
        assertTrue(custom.any { action -> action.label == "Increase" })
        assertTrue(custom.any { action -> action.label == "Decrease" })
        assertTrue(custom.first { action -> action.label == "Increase" }.action())
        assertTrue(custom.first { action -> action.label == "Decrease" }.action())
        composeTestRule.waitForIdle()
        assertEquals(-1, stepped)
        // The number stepper is a value picker with its value, range and click.
        val spinbox = nodeWithLabel("Track size")
        assertEquals(Role.ValuePicker, spinbox.config.getOrNull(SemanticsProperties.Role))
        assertEquals("14", spinbox.config.getOrNull(SemanticsProperties.StateDescription))
        assertTrue(spinbox.config.contains(SemanticsActions.OnClick))
        val spinRange = spinbox.config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)
        assertEquals(14f, spinRange?.current ?: Float.NaN)
        assertEquals(8f..32f, spinRange?.range)
        assertEquals(11, spinRange?.steps ?: -1)
        // It starts enabled and becomes disabled when its written enabled binding turns false.
        assertFalse(spinbox.config.contains(SemanticsProperties.Disabled))
        composeTestRule.runOnIdle {
            state.enabled.set(false)
        }
        composeTestRule.waitForIdle()
        assertTrue(nodeWithLabel("Track size").config.contains(SemanticsProperties.Disabled))
        assertTrue(nodeWithLabel("Folder: Songs").config.contains(SemanticsProperties.Disabled))
    }

    // What: `slotActions(node)` returns the custom actions a node carries, or an empty list.
    // Why: increase and decrease reach TalkBack as custom actions and the test reads their labels and handlers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function slotActions(node: SemanticsNode): CustomAccessibilityAction[] { return node.config.getOrNull(SemanticsActions.CustomActions) ?? []; }
    // ```
    private fun slotActions(node: SemanticsNode) =
        // Read the custom actions key, or an empty list when the node has none.
        node.config.getOrNull(SemanticsActions.CustomActions) ?: emptyList()

    // What: `expandableButtonOffersExpandAndCollapse` checks the folder trigger's expanded state and action.
    // Why: a screen reader hears whether the folder list is open and can open or close it through its action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('expandable button offers expand and collapse', () => { ... });
    // ```
    @Test
    fun expandableButtonOffersExpandAndCollapse() {
        // The generated state.
        val state = show()
        // The folder trigger node.
        val triggerNode = nodeWithLabel("Folder: Songs")
        // It starts collapsed.
        assertEquals("Collapsed", triggerNode.config.getOrNull(SemanticsProperties.StateDescription))
        // It offers an expand action and no collapse action.
        assertTrue(triggerNode.config.contains(SemanticsActions.Expand))
        assertFalse(triggerNode.config.contains(SemanticsActions.Collapse))
        // Running the expand action opens the folder list.
        composeTestRule.onNodeWithContentDescription("Folder: Songs")
            .performSemanticsAction(SemanticsActions.Expand) { expandAction -> check(expandAction()) }
        composeTestRule.waitForIdle()
        assertTrue(state.folderOpen.value)
        // Now it reads expanded and offers the collapse action instead.
        val openNode = nodeWithLabel("Folder: Songs")
        assertEquals("Expanded", openNode.config.getOrNull(SemanticsProperties.StateDescription))
        assertFalse(openNode.config.contains(SemanticsActions.Expand))
        assertTrue(openNode.config.contains(SemanticsActions.Collapse))
    }

    // What: `liveRegionsSpeakOnlyWhenWritten` checks the polite, assertive and off live-region values.
    // Why: a screen reader announces a message when it arrives and stays quiet for one the file marks off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('live regions speak only when written', () => { ... });
    // ```
    @Test
    fun liveRegionsSpeakOnlyWhenWritten() {
        // The generated screen.
        show()
        // The polite message is a polite live region, spoken once as its label and not again as a text node.
        assertEquals(
            LiveRegionMode.Polite,
            nodeWithLabel("Saved").config.getOrNull(SemanticsProperties.LiveRegion),
        )
        composeTestRule.onAllNodesWithText("Saved").assertCountEquals(0)
        // The alert is an assertive live region.
        assertEquals(
            LiveRegionMode.Assertive,
            nodeWithLabel("Alert").config.getOrNull(SemanticsProperties.LiveRegion),
        )
        // The quiet message carries no live region at all.
        assertNull(nodeWithLabel("Quiet").config.getOrNull(SemanticsProperties.LiveRegion))
    }

    // What: `textInputWrapperSpeaksLabelValuePlaceholderAndReadOnly` checks the text-input wrapper properties.
    // Why: TalkBack gets the field's name, value, placeholder hint and that it is read-only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('text input wrapper speaks label, value, placeholder and read-only', () => { ... });
    // ```
    @Test
    fun textInputWrapperSpeaksLabelValuePlaceholderAndReadOnly() {
        // The generated screen.
        show()
        // The template field wrapper has no Compose role and offers no click.
        val field = nodeWithLabel("Template")
        assertNull(field.config.getOrNull(SemanticsProperties.Role))
        assertFalse(field.config.contains(SemanticsActions.OnClick))
        // Its label is its name.
        assertEquals(listOf("Template"), field.config.getOrNull(SemanticsProperties.ContentDescription))
        // Its value is its state description.
        assertEquals("Title", field.config.getOrNull(SemanticsProperties.StateDescription))
        // Its placeholder is the hint.
        assertEquals("Type a template", field.config.getOrNull(SemanticsProperties.HintText))
        // Read-only means not editable.
        assertEquals(false, field.config.getOrNull(SemanticsProperties.IsEditable))
        // The group box is a named traversal group with its explanation after its name and no click.
        val groupBox = nodeWithLabel("Folder controls")
        assertNull(groupBox.config.getOrNull(SemanticsProperties.Role))
        assertEquals(true, groupBox.config.getOrNull(SemanticsProperties.IsTraversalGroup))
        assertFalse(groupBox.config.contains(SemanticsActions.OnClick))
        // Its place orders the reading and makes it no item of a list, which would hide what stands under it.
        assertEquals(0f, groupBox.config.getOrNull(SemanticsProperties.TraversalIndex))
        assertNull(groupBox.config.getOrNull(SemanticsProperties.CollectionItemInfo))
        assertEquals(
            listOf("Folder controls", "Actions for the chosen folder"),
            groupBox.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertNull(groupBox.config.getOrNull(SemanticsProperties.StateDescription))
        composeTestRule.onAllNodesWithText("Nothing extra").assertCountEquals(0)
        composeTestRule.onNodeWithContentDescription("Nothing extra").assertDoesNotExist()
    }

    // What: `aHiddenTextInputInsideATextInputWrapperIsSpokenAsThatWrapper` checks Slint's nested TextInput rule.
    // Why: a TextInput with role none inside an element with role text-input must be one field with the wrapper's
    // name and value and the field's typing, set-text and caret actions, not a silent field beside a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('adopted field is one typeable field named once', () => { ... });
    // ```
    @Test
    fun aHiddenTextInputInsideATextInputWrapperIsSpokenAsThatWrapper() {
        // The generated screen.
        show()
        // The single node carrying the wrapper's name.
        val field = composeTestRule.onNodeWithContentDescription("Adopted")
        // The node is a real editable field, not only a named box.
        field.assert(SemanticsMatcher.keyIsDefined(SemanticsActions.SetText))
        // The field's starting text is its value.
        assertEquals(
            "Title",
            field.fetchSemanticsNode().config.getOrNull(SemanticsProperties.EditableText)?.text,
        )
        // Moving the caret to the end reaches the field's selection action.
        field.performTextInputSelection(TextRange(5))
        composeTestRule.waitForIdle()
        // The field reports the caret place the listener chose.
        assertEquals(
            TextRange(5),
            field.fetchSemanticsNode().config.getOrNull(SemanticsProperties.TextSelectionRange),
        )
        // Typing through the field changes its text as a listener's keyboard does.
        field.performTextInput("!")
        composeTestRule.waitForIdle()
        // The typed character lands where the listener placed the caret.
        assertEquals(
            "Title!",
            field.fetchSemanticsNode().config.getOrNull(SemanticsProperties.EditableText)?.text,
        )
        // Setting the whole text through TalkBack reaches the same field.
        field.performTextReplacement("Other")
        composeTestRule.waitForIdle()
        // The field holds the text the listener set.
        assertEquals(
            "Other",
            field.fetchSemanticsNode().config.getOrNull(SemanticsProperties.EditableText)?.text,
        )
        // The hidden input adds no second editable node.
        composeTestRule.onAllNodes(hasSetTextAction()).assertCountEquals(1)
    }

    // What: `aButtonReadsItsChildWordsInOneNode` checks a touch-area button with a visible text child.
    // Why: TalkBack focuses the button once and hears the words drawn in it as part of that node, not as a second stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('button reads its child words in one node', () => { ... });
    // ```
    @Test
    fun aButtonReadsItsChildWordsInOneNode() {
        // The generated screen.
        show()
        // The button node that carries the visible words.
        val button = nodeWithLabel("Button with words")
        // Its role is a button.
        assertEquals(Role.Button, button.config.getOrNull(SemanticsProperties.Role))
        // The child's visible words reach the button node itself.
        val texts = button.config.getOrNull(SemanticsProperties.Text)?.map { it.text } ?: emptyList()
        assertTrue("button node carried $texts", texts.contains("Visible words"))
    }

    // What: `listItemWithBothSelectionFlagsFalseSaysNothingAboutSelection` checks a list row that cannot be selected.
    // Why: a row whose selectable and selected flags are both false must not tell TalkBack it is not selected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('row with both selection flags false has no selection state', () => { ... });
    // ```
    @Test
    fun listItemWithBothSelectionFlagsFalseSaysNothingAboutSelection() {
        // The generated screen.
        show()
        // The row with both selection flags false.
        val row = nodeWithLabel("Unselectable row")
        // It carries no selected state at all.
        assertNull(row.config.getOrNull(SemanticsProperties.Selected))
    }

    // What: `aLayoutCarriesItsSpokenLabel` checks the semantics of a box layout.
    // Why: a fact cell written as a VerticalLayout with accessible-role and accessible-label must reach TalkBack.
    @Test
    fun aLayoutCarriesItsSpokenLabel() {
        show()
        val layout = nodeWithLabel("Fact, 42")
        assertEquals(listOf("Fact, 42"), layout.config.getOrNull(SemanticsProperties.ContentDescription))
    }

    // What: `semanticsHoldAtTwoHundredPercentTextAndRightToLeft` draws the screen at double text and mirrored direction.
    // Why: a listener using large text or a right-to-left language still hears the same roles, names, states and list places.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('semantics hold at 200 percent text and right to left', () => { ... });
    // ```
    @Test
    fun semanticsHoldAtTwoHundredPercentTextAndRightToLeft() {
        // The generated state.
        val state = AccessibilitySampleState()
        // Draw the screen under the large-text right-to-left device answers.
        composeTestRule.setContent {
            MaterialTheme {
                // The current density before the test doubles its font scale.
                val density = LocalDensity.current
                // Override text scale and reading direction for the generated screen.
                CompositionLocalProvider(
                    LocalDensity provides Density(density.density, 2f),
                    LocalLayoutDirection provides LayoutDirection.Rtl,
                ) {
                    AccessibilitySample(state)
                }
            }
        }
        // Wait for layout at the new density and direction.
        composeTestRule.waitForIdle()
        // The button keeps its role, and its explanation after its name.
        val button = nodeWithLabel("Open folder")
        assertEquals(Role.Button, button.config.getOrNull(SemanticsProperties.Role))
        assertEquals(
            listOf("Open folder", "Shows the chosen folder"),
            button.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertNull(button.config.getOrNull(SemanticsProperties.StateDescription))
        // The switch keeps its role, its On or Off state and its supporting text beside its name.
        val switch = nodeWithLabel("Play on select")
        assertEquals(Role.Switch, switch.config.getOrNull(SemanticsProperties.Role))
        assertEquals(ToggleableState.Off, switch.config.getOrNull(SemanticsProperties.ToggleableState))
        assertEquals(
            listOf("Play on select", "Starts the chosen song"),
            switch.config.getOrNull(SemanticsProperties.ContentDescription),
        )
        assertNull(switch.config.getOrNull(SemanticsProperties.StateDescription))
        // The list keeps its count and each row keeps its place and separate description.
        assertEquals(
            CollectionInfo(2, 1),
            nodeWithLabel("Folders").config.getOrNull(SemanticsProperties.CollectionInfo),
        )
        val row = nodeWithLabel("Beta").config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals(1, row?.rowIndex ?: -1)
        assertEquals(1, row?.rowSpan ?: -1)
        assertEquals("Current folder", nodeWithLabel("Beta").config.getOrNull(SemanticsProperties.StateDescription))
        // A click still changes the written state in that direction and scale.
        composeTestRule.onNodeWithContentDescription("Play on select").performClick()
        composeTestRule.waitForIdle()
        assertTrue(state.playOnSelect.value)
        assertEquals(
            ToggleableState.On,
            nodeWithLabel("Play on select").config.getOrNull(SemanticsProperties.ToggleableState),
        )
    }
}
