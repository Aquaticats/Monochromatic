package screensonce.runtime

// What: `import androidx.compose.foundation.layout.Box` is Compose's plain container.
// Why: a layout element's authored accessibility semantics wrap that layout in one Box node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `import androidx.compose.foundation.layout.fillMaxSize` makes the wrapper take the place its parent gives it.
// Why: the accessibility wrapper around a layout must not change the layout's measured size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize
// What: `import androidx.compose.runtime.Composable` marks the semantics wrapper as a drawn function.
// Why: generated screen code calls the wrapper around a layout element's composable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `import androidx.compose.ui.Modifier` carries the accessibility modifiers.
// Why: every generated element applies its screen-reader semantics through a modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `import androidx.compose.ui.semantics.*` names the Compose semantics properties and actions.
// Why: TalkBack receives Slint's role, name, description, value, state, range, list place and actions through them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CollectionInfo, CollectionItemInfo, CustomAccessibilityAction, LiveRegionMode, ProgressBarRangeInfo, Role, SemanticsProperties, SemanticsPropertyReceiver, clearAndSetSemantics, collapse, collectionInfo, collectionItemInfo, customActions, disabled, expand, hintText, liveRegion, onClick, progressBarRangeInfo, role, selectableGroup, semantics, setProgress, stateDescription, toggleableState, selected } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.hintText
// What: `import androidx.compose.ui.semantics.isTraversalGroup` is Compose's semantics property that makes one node read its children as a group.
// Why: a Slint groupbox has no Compose role, so the group boundary is expressed as a traversal group around its labelled children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTraversalGroup } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
// What: `import androidx.compose.ui.semantics.onLongClick` attaches the long-press action TalkBack reaches with double tap and hold.
// Why: a row's menu opens on a long press, so its accessible action must be the long-click action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onLongClick } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selectableGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
// What: `import androidx.compose.ui.semantics.traversalIndex` names Compose's order key for screen-reader traversal.
// Why: an item with an authored place keeps that reading order even when the visual layout wraps it into rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { traversalIndex } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.semantics.selected

// What: `import androidx.compose.ui.semantics.getTextLayoutResult` exposes a measured text layout to accessibility services.
// Why: an elided text reports the visible layout it drew through this action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getTextLayoutResult } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.getTextLayoutResult

// What: `import androidx.compose.ui.semantics.text` sets the words a screen reader reads for a text node.
// Why: an elided text still carries its full characters into the semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { text } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.text

// What: `import androidx.compose.ui.text.AnnotatedString` is Compose's text with spans.
// Why: an elided text reports its whole characters as a spoken AnnotatedString.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.AnnotatedString

// What: `import androidx.compose.ui.text.TextLayoutResult` is a text's measured layout result.
// Why: accessibility services query the layout of elided text through this result.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult

// What: `enum class AccessibleLiveness` is Slint's `AccessibleLiveness` values.
// Why: a `.slint` file's `accessible-live-region` property holds one of these three values.
//
// In TS you'd write (pseudocode):
// ```ts
// enum AccessibleLiveness { Off, Polite, Assertive }
// ```
enum class AccessibleLiveness {
    // Changes are not announced unless the user asks.
    Off,
    // Changes are announced without interrupting the user.
    Polite,
    // Changes are announced as soon as possible.
    Assertive,
}

// What: `fun AccessibleRole?.slintRole()` maps one Slint role to Compose's Role enum.
// Why: Compose has fewer roles than Slint; roles it lacks keep their name and state through the other semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRole(role?: AccessibleRole): Role | undefined
// ```
private fun AccessibleRole?.slintRole(): Role? = when (this) {
    // A button that runs an action.
    AccessibleRole.Button -> Role.Button
    // A box that can be checked.
    AccessibleRole.Checkbox -> Role.Checkbox
    // A field with a list of choices.
    AccessibleRole.Combobox -> Role.DropdownList
    // An on/off switch.
    AccessibleRole.Switch -> Role.Switch
    // A radio button.
    AccessibleRole.RadioButton -> Role.RadioButton
    // A tab.
    AccessibleRole.Tab -> Role.Tab
    // A picture.
    AccessibleRole.Image -> Role.Image
    // One item of a list opens it like a button in the hand-written player.
    AccessibleRole.ListItem -> Role.Button
    // A box holding a number is a value picker, and it moves with its increment and decrement actions.
    AccessibleRole.Spinbox -> Role.ValuePicker
    // Any other Slint role has no separate Compose Role value.
    else -> null
}

// What: `fun AccessibleRole?.takesClickAction()` says whether the element offers TalkBack a click action.
// Why: lists, groups, sliders and text fields inherit a default action from a focus stop but the hand-written player gives them no click.
//
// In TS you'd write (pseudocode):
// ```ts
// function takesClickAction(role?: AccessibleRole): boolean {
//   return ![
//     AccessibleRole.None, AccessibleRole.Groupbox, AccessibleRole.List, AccessibleRole.RadioGroup,
//     AccessibleRole.Slider, AccessibleRole.Text, AccessibleRole.TextInput, AccessibleRole.Table,
//     AccessibleRole.Tree, AccessibleRole.ProgressIndicator, AccessibleRole.WindowTitleBar,
//     AccessibleRole.Banner, AccessibleRole.Complementary, AccessibleRole.ContentInfo,
//     AccessibleRole.Form, AccessibleRole.Main, AccessibleRole.Navigation, AccessibleRole.Region,
//     AccessibleRole.Search,
//   ].includes(role);
// }
// ```
private fun AccessibleRole?.takesClickAction(): Boolean = when (this) {
    // A hidden or plain container role has no click of its own.
    AccessibleRole.None,
    AccessibleRole.Groupbox,
    AccessibleRole.List,
    AccessibleRole.RadioGroup,
    // A slider is moved by its progress action, not a click.
    AccessibleRole.Slider,
    // Plain text and text fields are not click buttons.
    AccessibleRole.Text,
    AccessibleRole.TextInput,
    // Landmark, table and progress roles are not click buttons either.
    AccessibleRole.Table,
    AccessibleRole.Tree,
    AccessibleRole.ProgressIndicator,
    AccessibleRole.WindowTitleBar,
    AccessibleRole.Banner,
    AccessibleRole.Complementary,
    AccessibleRole.ContentInfo,
    AccessibleRole.Form,
    AccessibleRole.Main,
    AccessibleRole.Navigation,
    AccessibleRole.Region,
    AccessibleRole.Search -> false
    // Buttons, switches, radio buttons, list items, steppers and every other control can be clicked.
    else -> true
}

// What: `fun ItemState.hasAccessibleSemantics()` says whether any written accessibility data exists on the element.
// Why: an element with no accessibility data adds no semantics node and costs nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function hasAccessibleSemantics(state: ItemState): boolean { return state.accessibleRole.value !== null || ...; }
// ```
fun ItemState.hasAccessibleSemantics(): Boolean =
    // Any authored role, name, description, value, state, list place, region, input flag or action counts.
    accessibleRole.value != null ||
        accessibleLabel.value != null ||
        accessibleDescription.value != null ||
        accessibleValue.value != null ||
        accessibleValueMinimum.value != null ||
        accessibleValueMaximum.value != null ||
        accessibleValueStep.value != null ||
        accessibleChecked.value != null ||
        accessibleCheckable.value != null ||
        !accessibleEnabled.value ||
        accessibleExpanded.value != null ||
        accessibleExpandable.value != null ||
        accessibleItemIndex.value != null ||
        accessibleItemCount.value != null ||
        accessibleItemSelected.value != null ||
        accessibleItemSelectable.value != null ||
        accessibleDelegateFocus.value != null ||
        accessibleLiveRegion.value != null ||
        accessibleReadOnly.value != null ||
        accessiblePlaceholderText.value != null ||
        actionDefault.f != null ||
        actionIncrement.f != null ||
        actionDecrement.f != null ||
        actionSetValue.f != null ||
        actionExpand.f != null

// What: `fun leadingNumber(text)` reads the number a value word starts with, as in "100%" or "0%, silent".
// Why: a slider's written value may be words for the spoken state while its progress range still needs the number.
//
// In TS you'd write (pseudocode):
// ```ts
// function leadingNumber(text: string): number | null { const m = /^-?\d+(?:\.\d+)?/.exec(text); return m ? Number(m[0]) : null; }
// ```
private fun leadingNumber(text: String): Float? {
    // Leading sign, digits and optional fraction of the spoken value.
    val end = text.indexOfFirst { character ->
        character != '-' && character != '.' && !character.isDigit()
    }.let { index -> if (index < 0) text.length else index }
    // The number at the start, or null when the text starts with something else.
    val prefix = text.substring(0, end)
    // Number text that is only a sign or dot has no value.
    return if (prefix.isEmpty() || prefix == "-" || prefix == ".") null else prefix.toFloatOrNull()
}

// What: `fun SemanticsPropertyReceiver.applySlintAccessibility(state, fallbackAction)` writes one element's semantics.
// Why: TalkBack gets the same role, name, description, value, state, list place, range and actions the `.slint` file wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// function applySlintAccessibility(receiver: SemanticsPropertyReceiver, state: ItemState, fallbackAction?: () => void): void
// ```
internal fun SemanticsPropertyReceiver.applySlintAccessibility(
    state: ItemState,
    fallbackAction: (() -> Unit)?,
    includeAccessibleValue: Boolean = true,
) {
    // The authored role, or null when the source named none.
    val roleValue = state.accessibleRole.value
    // Compose's role when it has a matching value.
    roleValue.slintRole()?.let { role = it }
    // The name a screen reader reads, or null when empty or absent.
    val label = state.accessibleLabel.value?.takeIf { it.isNotEmpty() }
    // The longer description, or null when empty or absent.
    val description = state.accessibleDescription.value?.takeIf { it.isNotEmpty() }
    // The current value as words, or null when empty or absent; a spoken text field carries its own text.
    val value = if (includeAccessibleValue) {
        state.accessibleValue.value?.takeIf { it.isNotEmpty() }
    } else {
        null
    }
    // Whether the element is open, or null when the source did not say.
    val expanded = state.accessibleExpanded.value
    // Whether the element can be expanded.
    val expandable = state.accessibleExpandable.value == true
    // The spoken name and what follows it. TalkBack says a state before the name, so only what is a state goes there.
    val spokenNames = ArrayList<String>()
    // A list item's description says how it stands in its list, such as "Current track"; a slider's description is its
    // spoken state on a host whose numeric value carries the place; any other one explains its name.
    val descriptionIsState = description != null && description != label && description != value &&
        (roleValue == AccessibleRole.ListItem || roleValue == AccessibleRole.Slider)
    // The label is the spoken name, or the description when the source gave no label and it is not a state.
    val name = label ?: if (descriptionIsState) null else description
    // Add the name when the source wrote one.
    if (name != null) spokenNames.add(name)
    // An explanation follows the name.
    if (!descriptionIsState && description != null && description != name && description != value) {
        spokenNames.add(description)
    }
    // Attach the list only when it has a part.
    if (spokenNames.isNotEmpty()) this[SemanticsProperties.ContentDescription] = spokenNames
    // The state description parts, joined in the order they are spoken.
    val stateParts = ArrayList<String>()
    // A slider with a description speaks that description as its state instead of its numeric range value.
    val valueIsSpokenState = !(roleValue == AccessibleRole.Slider && description != null && description != value)
    // The authored value is spoken as the state.
    if (value != null && valueIsSpokenState) stateParts.add(value)
    // Add a description that does not repeat the name or the value.
    if (descriptionIsState) stateParts.add(description)
    // An expandable element says whether it is open or closed.
    if (expandable || expanded != null) {
        // The open state is spoken as Expanded, otherwise Collapsed.
        stateParts.add(if (expanded == true) "Expanded" else "Collapsed")
    }
    // Attach the joined state description when it has a part.
    if (stateParts.isNotEmpty()) stateDescription = stateParts.joinToString(", ")
    // A checkbox and a switch report their checked state through Compose's toggleable state.
    val checkable = state.accessibleCheckable.value
    // The authored checked value, or null when absent.
    val checked = state.accessibleChecked.value
    // A radio button reports selected or not selected, as the hand-written player's radio buttons do.
    if (roleValue == AccessibleRole.RadioButton) {
        // Map the authored checked flag onto selection so TalkBack never says checked.
        if (checked != null || checkable == true) selected = checked == true
    } else if (checked != null || checkable == true) {
        // Checked true is On, false and unknown are Off.
        toggleableState = if (checked == true) ToggleableState.On else ToggleableState.Off
    }
    // A groupbox has no Compose role, so its children are read as one named traversal group.
    if (roleValue == AccessibleRole.Groupbox) isTraversalGroup = true
    // An item that can be selected or has a selected state reports its selection.
    val itemSelected = state.accessibleItemSelected.value
    // Whether the source says the item can be selected.
    val itemSelectable = state.accessibleItemSelectable.value
    // Emit Selected only when the source says the item is selectable or selected; two false flags mean no selection at all.
    if (itemSelected == true || itemSelectable == true) {
        // A selected property of true says selected; false or absent says not selected.
        selected = itemSelected == true
    }
    // A disabled element says so when its authored enabled binding is false.
    if (!state.accessibleEnabled.value) disabled()
    // A live region announces changes with the urgency the source names.
    when (state.accessibleLiveRegion.value) {
        // Polite announcements do not interrupt.
        AccessibleLiveness.Polite -> liveRegion = LiveRegionMode.Polite
        // Assertive announcements interrupt.
        AccessibleLiveness.Assertive -> liveRegion = LiveRegionMode.Assertive
        // Off and absent emit no live region.
        else -> {}
    }
    // The item count says how many items the list has.
    val itemCount = state.accessibleItemCount.value
    // The item's place in that list, or null when absent.
    val itemIndex = state.accessibleItemIndex.value
    // A container's count becomes its collection info; an item's place becomes its collection item info.
    if (itemCount != null && itemIndex == null) {
        // One vertical column of itemCount rows.
        collectionInfo = CollectionInfo(rowCount = itemCount, columnCount = 1)
    }
    // An item with a place records its zero-based row.
    if (itemIndex != null) {
        // A group that only has a place in the reading order is no item of a list. Android would read it as one, and
        // would also take an item for something that covers what lies under it, so the stops there would be lost.
        if (roleValue != AccessibleRole.Groupbox) {
            // One cell in the list's single column.
            collectionItemInfo = CollectionItemInfo(
                rowIndex = itemIndex,
                rowSpan = 1,
                columnIndex = 0,
                columnSpan = 1,
            )
        }
        // The authored place also orders TalkBack's traversal when the layout wraps the items into rows.
        traversalIndex = itemIndex.toFloat()
    }
    // A radio group says it is one selectable group.
    if (roleValue == AccessibleRole.RadioGroup) selectableGroup()
    // Smallest and largest values of a slider or progress indicator, when both are written.
    val minimum = state.accessibleValueMinimum.value
    // Largest value, or null when absent.
    val maximum = state.accessibleValueMaximum.value
    // Emit a progress range when the source writes both ends.
    if (minimum != null && maximum != null) {
        // Use the number the value starts with, otherwise the minimum.
        val current = (value?.let { text -> leadingNumber(text) } ?: minimum).coerceIn(minimum, maximum)
        // The authored step size, or null when absent.
        val step = state.accessibleValueStep.value
        // Compose counts the steps between the ends, so a 5 step over 0 to 100 is 19 interior steps.
        val steps = if (step != null && step > 0f && maximum > minimum) {
            (((maximum - minimum) / step).toInt() - 1).coerceAtLeast(0)
        } else {
            0
        }
        // Attach the range, current value and step count.
        progressBarRangeInfo = ProgressBarRangeInfo(current = current, range = minimum..maximum, steps = steps)
    }
    // A placeholder for a text field is its hint text.
    val placeholder = state.accessiblePlaceholderText.value?.takeIf { it.isNotEmpty() }
    // Attach the hint when the source wrote one.
    if (placeholder != null) hintText = placeholder
    // A text input or a source that wrote read-only says whether the field is editable.
    val readOnly = state.accessibleReadOnly.value
    // Emit the editable flag for a text-input role or an authored read-only binding.
    if (readOnly != null || roleValue == AccessibleRole.TextInput) {
        // Read-only means not editable.
        this[SemanticsProperties.IsEditable] = readOnly != true
    }
    // The default action is the authored one, or the fallback click of a touch area.
    val defaultAction = state.actionDefault.f ?: fallbackAction
    // Attach the default action to the click semantics only for roles that offer a click.
    if (defaultAction != null && roleValue.takesClickAction()) {
        // TalkBack names the action with the label when there is one.
        onClick(label = label ?: description ?: "Activate") {
            defaultAction()
            true
        }
    }
    // A set-value action becomes Compose's progress action, passing the requested number as text.
    val setValueAction = state.actionSetValue.f
    // Attach the progress action when the source wrote one.
    if (setValueAction != null) {
        // Pass the requested value in the text form Slint's callback receives.
        setProgress(label = label ?: "Set value") { requested ->
            setValueAction(numberText(requested))
            true
        }
    }
    // Custom actions collect the increment, decrement and other named actions.
    val custom = ArrayList<CustomAccessibilityAction>()
    // The increment action raises the value.
    val incrementAction = state.actionIncrement.f
    // Add the increase action when the source wrote it.
    if (incrementAction != null) {
        // TalkBack shows the action with this label.
        custom.add(CustomAccessibilityAction("Increase") {
            incrementAction()
            true
        })
    }
    // The decrement action lowers the value.
    val decrementAction = state.actionDecrement.f
    // Add the decrease action when the source wrote it.
    if (decrementAction != null) {
        // TalkBack shows the action with this label.
        custom.add(CustomAccessibilityAction("Decrease") {
            decrementAction()
            true
        })
    }
    // Attach the custom actions when there are any.
    if (custom.isNotEmpty()) customActions = custom
    // An expand action opens or closes an expandable element; without an open state it is the element's secondary long press.
    val expandAction = state.actionExpand.f
    // Attach expand, collapse or the long press according to what the source authored.
    if (expandAction != null) {
        // A source with an expanded state or an expandable flag means Expand or Collapse.
        if (expandable || expanded != null) {
            // An open element offers collapse; a closed one offers expand.
            if (expanded == true) {
                collapse(label = label ?: "Collapse") {
                    expandAction()
                    true
                }
            } else {
                expand(label = label ?: "Expand") {
                    expandAction()
                    true
                }
            }
        } else {
            // A secondary action with no open state opens the row's menu on TalkBack's double tap and hold.
            onLongClick(label = "Open menu") {
                expandAction()
                true
            }
        }
    }
}

// What: `fun Modifier.slintSemantics(state, fallbackAction, mergesDescendants)` attaches one element's written semantics to a node.
// Why: every drawn builtin and component calls this one place so TalkBack hears the same meaning everywhere.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSemantics(modifier: Modifier, state: ItemState, fallbackAction?: () => void, mergesDescendants = false): Modifier
// ```
fun Modifier.slintSemantics(
    state: ItemState,
    fallbackAction: (() -> Unit)? = null,
    // True when the element's children's words belong to this one accessible node, as a button merges its texts.
    mergesDescendants: Boolean = false,
): Modifier {
    // A wrapper whose hidden TextInput speaks its words adds no node of its own, as Slint exposes the input once.
    if (state.accessibleHandedToTextInput) {
        return this
    }
    // An explicit none gives the element no accessibility node of its own, while its children keep theirs, as
    // Slint's `accessible-role: none` does on a container such as a list or the box around a query field.
    if (state.accessibleRole.value == AccessibleRole.None) {
        return this
    }
    // Without authored semantics and without a fallback there is nothing to add.
    if (!state.hasAccessibleSemantics() && fallbackAction == null) {
        return this
    }
    // Attach the authored semantics in one node, merging its children's words when the caller asks.
    return this.semantics(mergeDescendants = mergesDescendants) {
        applySlintAccessibility(state, fallbackAction)
    }
}

// What: `fun Modifier.slintMeasuredTextSemantics(state, spokenText, textLayout, extraSemantics)` attaches the semantics of a text drawn from a measured layout.
// Why: an elided text keeps its full spoken words, its authored label once, its visible layout and any extra role such as a heading.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintMeasuredTextSemantics(modifier: Modifier, state: ItemState, spokenText: AnnotatedString, textLayout: () => TextLayoutResult, extraSemantics?: (receiver: SemanticsPropertyReceiver) => void): Modifier
// ```
fun Modifier.slintMeasuredTextSemantics(
    state: ItemState,
    spokenText: AnnotatedString,
    textLayout: () -> TextLayoutResult,
    extraSemantics: (SemanticsPropertyReceiver.() -> Unit)? = null,
): Modifier {
    // A wrapper whose hidden TextInput speaks its words adds no node of its own, as Slint exposes the input once.
    if (state.accessibleHandedToTextInput) {
        return this
    }
    // An explicit none removes the element and its children from the accessibility tree.
    if (state.accessibleRole.value == AccessibleRole.None) {
        // The written element id stays a test tag even when the measured text clears its semantics.
        val testId = state.slintTestId.value
        return this.clearAndSetSemantics {
            if (testId.isNotEmpty()) {
                this[SemanticsProperties.TestTag] = testId
                // Keep the drawn layout queryable by its test tag without speaking the drawn words.
                getTextLayoutResult(
                    action = { results ->
                        results.add(textLayout())
                        true
                    },
                )
            }
        }
    }
    // An authored label replaces the drawn characters as the spoken name.
    if (state.accessibleLabel.value != null) {
        // The written element id stays a test tag on the node that speaks the label.
        val testId = state.slintTestId.value
        return this.clearAndSetSemantics {
            if (testId.isNotEmpty()) {
                this[SemanticsProperties.TestTag] = testId
            }
            applySlintAccessibility(state, null)
            // Extra semantics, such as a heading role, belong to the node that speaks the label.
            extraSemantics?.invoke(this)
            getTextLayoutResult(
                action = { results ->
                    results.add(textLayout())
                    true
                },
            )
        }
    }
    // Other authored semantics keep the full spoken text and the visible layout beside them.
    return this.semantics {
        applySlintAccessibility(state, null)
        // Extra semantics, such as a heading role, join the node that reads the text.
        extraSemantics?.invoke(this)
        text = spokenText
        getTextLayoutResult(
            action = { results ->
                results.add(textLayout())
                true
            },
        )
    }
}

// What: `fun Modifier.slintTextSemantics(state, extraSemantics)` attaches a text's written semantics without reading it twice.
// Why: a text with its own label says that label once instead of its drawn characters and the label together, and carries any extra role such as a heading.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintTextSemantics(modifier: Modifier, state: ItemState, extraSemantics?: (receiver: SemanticsPropertyReceiver) => void): Modifier
// ```
fun Modifier.slintTextSemantics(
    state: ItemState,
    extraSemantics: (SemanticsPropertyReceiver.() -> Unit)? = null,
): Modifier {
    // The written element id stays a test tag even when the text clears its semantics.
    val testId = state.slintTestId.value
    // A wrapper whose hidden TextInput speaks its words adds no node of its own, as Slint exposes the input once.
    if (state.accessibleHandedToTextInput) {
        return Modifier.slintTestTag(state)
    }
    // An explicit none clears the text's own semantics.
    if (state.accessibleRole.value == AccessibleRole.None) {
        return Modifier.clearAndSetSemantics {
            if (testId.isNotEmpty()) this[SemanticsProperties.TestTag] = testId
        }
    }
    // Without authored semantics and without extra semantics MaterialText keeps its own text semantics.
    if (!state.hasAccessibleSemantics() && extraSemantics == null) {
        return Modifier.slintTestTag(state)
    }
    // An authored label replaces the drawn characters as the spoken name.
    if (state.accessibleLabel.value != null) {
        return Modifier.clearAndSetSemantics {
            if (testId.isNotEmpty()) this[SemanticsProperties.TestTag] = testId
            applySlintAccessibility(state, null)
            // Extra semantics, such as a heading role, belong to the node that speaks the label.
            extraSemantics?.invoke(this)
        }
    }
    // Other authored semantics, such as a live region, keep the text semantics beside them.
    return Modifier.semantics {
        applySlintAccessibility(state, null)
        // Extra semantics, such as a heading role, join the node that reads the text.
        extraSemantics?.invoke(this)
    }.slintTestTag(state)
}

// What: `@Composable fun SlintSemantics(state, content)` wraps a layout element with its authored semantics.
// Why: a layout such as a list or group must carry its role and count on a node above its children.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintSemantics(state: ItemState, content: @Composable () -> Unit) { if (!state.visible.value) return; Box(Modifier.fillMaxSize().slintSemantics(state)) { content() } }
// ```
@Composable
fun SlintSemantics(
    state: ItemState,
    content: @Composable () -> Unit,
) {
    // A hidden layout draws and speaks nothing.
    if (!state.visible.value) {
        return
    }
    // The box takes the parent's constraints and carries the layout's semantics.
    Box(
        modifier = Modifier.fillMaxSize().slintSemantics(state),
        propagateMinConstraints = true,
    ) {
        // Draw the layout itself inside the semantics node.
        content()
    }
}
