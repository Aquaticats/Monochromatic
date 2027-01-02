// What: this file gives a generated `TextInput` element its own layout state and Compose view, wrapping the
// real text field support of `SlintTextInput.kt`.
// Why: generated bindings read and write `Prop`s and changed callbacks while the text field keeps its Compose
// state object, UTF-8 byte offsets and input-method composition, so one wrapper connects the two.
package screensonce.runtime

// What: `import androidx.compose.foundation.layout.fillMaxSize` makes the field fill the box its parent placed.
// Why: Slint's TextInput expands to its parent's geometry unless a width or height is written.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What: `import androidx.compose.runtime.Composable` marks the support view that draws the field.
// Why: generated screens call `TextInput(state)` from their composable tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.DisposableEffect` runs a block when this composable leaves composition.
// Why: a field that held focus clears its generated has-focus property then, so its written changed handler runs
// and no later screen inherits its focus zone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DisposableEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.DisposableEffect

// What: `import androidx.compose.runtime.snapshots.Snapshot` is one consistent view of the observable values.
// Why: the field's looks are written while the screen is composed, and comparing them first must not subscribe this view to them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What: `import androidx.compose.runtime.SideEffect` runs the property sync after composition commits.
// Why: generated `Prop` values must reach the text field state without writing Compose state during composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SideEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect
// What: `import androidx.compose.runtime.getValue` lets `by` read the value behind a property.
// Why: the measurer is kept in an observed state and read like a plain property.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a getter reads the value, so there is nothing to import.
// ```
import androidx.compose.runtime.getValue
// What: `import androidx.compose.runtime.mutableStateOf` makes a value whose readers Compose observes.
// Why: sizes that were worked out without the measurer are worked out again when it arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from '@preact/signals-core';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `import androidx.compose.runtime.setValue` lets `by` write the value behind a property.
// Why: the composable installs the measurer by plain assignment.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a setter writes the value, so there is nothing to import.
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.Modifier` carries the field's test tag and opacity.
// Why: generated tests find the drawn field by the written element id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.graphics.Brush` types Slint's `color` property, which is a brush.
// Why: the text field support takes one colour, so the wrapper turns a solid brush into its colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` types the selection colours the field support reads.
// Why: Slint's selection foreground and background properties are colours, not brushes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` holds the one colour of a solid brush.
// Why: a generated colour binding wraps its colour in `SolidColor`, and the support field wants that inner colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `import androidx.compose.ui.semantics.SemanticsPropertyReceiver` names the receiver of a wrapper's semantics.
// Why: an adopted wrapper hands its authored name, description and state to the inner field's semantics node.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsPropertyReceiver } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsPropertyReceiver

// What: `class TextInputTextProp` is the `text` property of a generated `TextInput` state.
// Why: the authored binding writes the field and a user edit must write the property back without losing an input
// method's composing letters, so the property owns both directions of the text.
//
// In TS you'd write (pseudocode):
// ```ts
// class TextInputTextProp {
//   private backing = new Prop('');
//   get value() { return this.backing.value; }
//   set value(v) { this.backing.value = v; this.pushToField(v); }
//   bind(compute) { this.backing.bind(compute); }
//   adopt(v) { this.backing.set(v); }
// }
// ```
class TextInputTextProp(
    // The text field state whose committed text this property mirrors.
    private val field: SlintTextInputState,
) {
    // What: `backing` holds the stored value, its recomputing binding and the changed callback queue.
    // Why: the generator's written bindings and changed callbacks use the same `Prop` rules as every other element.
    private val backing = Prop("", true)

    // What: `var value` reads the binding or stored text and writing it pushes the text into the field.
    // Why: generated property reads say `.value` and generated assignments say `.set(...)`.
    var value: String
        // The read evaluates any binding the `.slint` file wrote.
        get() = backing.value
        // The write stores the text, drops the binding, and updates the field's own state.
        set(newValue) {
            backing.value = newValue
            pushToField(newValue)
        }

    // What: `fun init(initial)` installs a constant text and pushes it to the field at once.
    // Why: an init callback may set the field's text before any composition runs.
    fun init(initial: String) {
        backing.init(initial)
        pushToField(initial)
    }

    // What: `fun bind(compute)` installs a recomputing `.slint` binding.
    // Why: a binding such as `text: root.draft` follows the property it reads.
    fun bind(compute: () -> String) {
        backing.bind(compute)
        // Push the first value so an element's init sees the bound text before composition starts.
        pushToField(backing.value)
    }

    // What: `fun set(newValue)` is the generated setter of a property assignment.
    // Why: handlers write `self.text = ...` through this method.
    fun set(newValue: String) {
        value = newValue
    }

    // What: `fun linkTwoWay(other)` shares this field's text with another generated property.
    // Why: a `.slint` `text <=> root.draft-text` keeps both sides one property, with the right side winning at the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkTwoWay(other: Prop<string>) { this.backing.linkTwoWay(other); }
    // ```
    fun linkTwoWay(other: Prop<String>) {
        backing.linkTwoWay(other)
        // Push the other side's value so an element's init, such as select-all, sees the linked text.
        pushToField(backing.value)
    }

    // What: `fun onChanged(handler)` installs a written `changed text =>` callback.
    // Why: the changed callback runs later when the text differs from the value at its last run.
    fun onChanged(handler: () -> Unit) {
        backing.onChanged(handler)
    }

    // What: `fun observe()` reads the property during composition so its changed callback sees a new value.
    // Why: the generated composable calls `observe()` for every property with a changed callback.
    fun observe() {
        backing.observe()
    }

    // What: `fun adopt(newValue)` takes a user edit from the field without pushing it back.
    // Why: a user edit replaces a written text binding in Slint, while the field already holds the typed letters.
    fun adopt(newValue: String) {
        backing.set(newValue)
    }

    // What: `private fun pushToField(text)` writes external text into the field when it differs.
    // Why: calling the field setter with the committed text it already holds would discard composing letters.
    private fun pushToField(text: String) {
        if (field.text != text) {
            field.text = text
        }
    }
}

// What: `open class TextInputState : ItemState()` holds one generated `TextInput` element's layout, properties,
// callbacks and its Compose text field state.
// Why: the generator names this class for a written `TextInput`, binds its properties as `Prop`s, and draws it
// through `TextInput(state)`.
//
// In TS you'd write (pseudocode):
// ```ts
// class TextInputState extends ItemState {
//   field = new SlintTextInputState();
//   text = new TextInputTextProp(field);
//   fontSize = new Prop(14); ...;
// }
// ```
open class TextInputState : ItemState() {
    // What: `var metrics: SlintTextMetrics?` is the measurer the field's pure layout info uses.
    // Why: preferred-width and preferred-height must measure the same font and density Compose draws with.
    // It is observed: a layout keeps the sizes it worked out until something they read changes,
    // and a measurer that arrives late, or a new one after the text size changed, must make them be worked out again.
    var metrics: SlintTextMetrics? by mutableStateOf(null)

    // What: `override fun applyTextMetrics` installs the measurer on this text field state.
    // Why: a field inside a conditional or repeated row measured before its composable still measures with real metrics.
    override fun applyTextMetrics(slintMetrics: SlintTextMetrics) {
        super.applyTextMetrics(slintMetrics)
        metrics = slintMetrics
    }

    // What: `val field` is the real Compose text field state the support draws and edits.
    // Why: it owns the text, caret, selection and input method composition.
    val field = SlintTextInputState()

    // The editable text, written and read by the generated bindings.
    val text = TextInputTextProp(field)
    // Font size in logical pixels.
    val fontSize = Prop(14f)
    // Font weight from 100 to 900.
    val fontWeight = Prop(400)
    // Whether the text is italic.
    val fontItalic = Prop(false)
    // Extra spacing between letters in logical pixels.
    val letterSpacing = Prop(0f)
    // Slint's line-height factor of the field's font, one for its natural line height.
    val lineHeightFactor = Prop(1f)
    // The written font family name, empty to use the enclosing window default.
    val fontFamily = Prop("")
    // The written OpenType variation settings, empty to use the enclosing window default.
    val fontVariations = Prop<List<String>>(emptyList())
    // Text colour, or null for Material 3's default on-surface colour.
    val color = Prop<Brush?>(null)
    // Selection background colour, or null for Material 3's primary colour.
    val selectionBackgroundColor = Prop<Color?>(null)
    // Selection foreground colour, or null for Material 3's on-primary colour.
    val selectionForegroundColor = Prop<Color?>(null)
    // Horizontal alignment of the text inside the field.
    val horizontalAlignment = Prop(HorizontalAlignment.Start)
    // Vertical alignment of the text inside the field.
    val verticalAlignment = Prop(VerticalAlignment.Top)
    // How multi-line text wraps.
    val wrap = Prop(TextWrap.NoWrap)
    // Whether the field keeps its text on one line.
    val singleLine = Prop(true)
    // Whether editing is closed while selecting stays possible.
    val readOnly = Prop(false)
    // What kind of keyboard and text filter the field uses.
    val inputType = Prop(InputType.Text)
    // Whether the keyboard leaves the text as typed, with no suggestions or auto-capitalisation.
    val plainKeyboard = Prop(false)
    // Whether the field accepts focus, keys and touches.
    val enabled = Prop(true)
    // Whether the field currently holds keyboard focus; the field support writes it, so it owns a state cell.
    val hasFocus = Prop(false, true)
    // Whether any text is selected; the field support writes it, so it owns a state cell.
    val hasSelection = Prop(false, true)
    // The caret's UTF-8 byte offset into the text; the field support writes it, so it owns a state cell.
    val cursorPositionByteOffset = Prop(0, true)
    // The selection anchor's UTF-8 byte offset into the text; the field support writes it, so it owns a state cell.
    val anchorPositionByteOffset = Prop(0, true)
    // The characters an input method is still composing; the field support writes it, so it owns a state cell.
    val preeditText = Prop("", true)
    // Fires when the user changes the text.
    val edited = Cb<() -> Unit>()
    // Fires when Enter or the keyboard's done action accepts the field.
    val accepted = Cb<() -> Unit>()
    // Fires for a key press before the field handles it.
    val keyPressed = Cb<(KeyEvent) -> EventResult>()
    // Fires for a key release before the field handles it.
    val keyReleased = Cb<(KeyEvent) -> EventResult>()

    // What: `init` connects the field's callbacks to this state's generated handlers.
    // Why: the field support calls its own `edited` and key callbacks while generated code assigns the wrapper's.
    init {
        // A user edit becomes the property's text before the written `edited` handler reads it.
        field.edited = {
            text.adopt(field.text)
            edited.f?.invoke()
        }
        // An accept from the field reaches the written handler.
        field.accepted = {
            accepted.f?.invoke()
        }
        // A key press reaches the written handler, defaulting to reject as Slint's EventResult does.
        field.keyPressed = { event ->
            keyPressed.f?.invoke(event) ?: EventResult.Reject
        }
        // A key release reaches the written handler with the same default.
        field.keyReleased = { event ->
            keyReleased.f?.invoke(event) ?: EventResult.Reject
        }
    }

    // What: `override fun baseInfoH(ownHeight)` returns the field's horizontal layout budget from its text and font.
    // Why: a parent layout or a `preferred-width` binding asks this before Compose measures the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override baseInfoH(ownHeight: number): LayoutInfo { return textInputInfoH(metrics, text.value, ...); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo {
        // Without metrics yet, answer a rough width from the character count and size.
        val installed = metrics ?: return LayoutInfo(
            min = text.value.length * fontSize.value * 0.6f,
            preferred = text.value.length * fontSize.value * 0.6f,
        )
        // The real measurement uses the same font properties the view draws with. The metrics resolve the
        // written family themselves, so a measurement before the field's composable ran still uses it.
        return textInputInfoH(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            singleLine = singleLine.value,
            wrap = wrap.value,
            fontFamily = field.resolvedFontFamily
                ?: installed.fontFamilyResolver(field.fontFamily, field.fontVariations),
        )
    }

    // What: `override fun baseInfoV(assignedWidth)` returns the field's vertical layout budget at the width its parent solved.
    // Why: wrapped multi-line text's height depends on that width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override baseInfoV(assignedWidth: number): LayoutInfo { return textInputInfoV(metrics, text.value, ...); }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo {
        // Without metrics yet, answer one line's height.
        val installed = metrics ?: return LayoutInfo(
            min = fontSize.value,
            preferred = fontSize.value,
        )
        // The real measurement uses the same font properties the view draws with, as in `baseInfoH` above.
        return textInputInfoV(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            assignedWidth = assignedWidth,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            lineHeightFactor = lineHeightFactor.value,
            singleLine = singleLine.value,
            wrap = wrap.value,
            fontFamily = field.resolvedFontFamily
                ?: installed.fontFamilyResolver(field.fontFamily, field.fontVariations),
        )
    }

    // What: `fun setSelectionOffsets(anchor, focus)` is Slint's `set-selection-offsets` function.
    // Why: generated handlers place the caret or select a byte range through the field support.
    fun setSelectionOffsets(
        anchor: Int,
        focus: Int,
    ) {
        field.setSelectionOffsets(anchor, focus)
    }

    // What: `fun selectAll()` is Slint's `select-all` function.
    // Why: the number field selects its old number when typing starts.
    fun selectAll() {
        field.selectAll()
    }

    // What: `fun clearSelection()` is Slint's `clear-selection` function.
    // Why: generated screens keep the caret while removing the selected range.
    fun clearSelection() {
        field.clearSelection()
    }

    // What: `fun copy()` copies the selection through the field support.
    // Why: Slint's `copy` function is part of the field.
    fun copy() {
        field.copy()
    }

    // What: `fun cut()` copies and removes the selection through the field support.
    // Why: Slint's `cut` function is part of the field.
    fun cut() {
        field.cut()
    }

    // What: `fun paste()` inserts the clipboard text through the field support.
    // Why: Slint's `paste` function is part of the field.
    fun paste() {
        field.paste()
    }

    // What: `override fun focus()` asks the field for keyboard focus.
    // Why: Slint's `focus()` on a TextInput maps to the field support's own focus request until the keyboard
    // focus piece owns focus across elements.
    override fun focus() {
        field.focus()
    }

    // What: `override fun clearFocus()` removes keyboard focus when the field holds it.
    // Why: Slint's `clear-focus()` on a TextInput uses the field support's own focus manager.
    override fun clearFocus() {
        field.clearFocus()
    }
}

// What: `private fun solidColorOf(brush)` turns a Slint brush into the single colour the field support draws.
// Why: a solid colour binding is the only brush shape the text colour property uses; gradients fall back to
// Material 3's default colour.
//
// In TS you'd write (pseudocode):
// ```ts
// function solidColorOf(brush: Brush | null): Color | null { return brush instanceof SolidColor ? brush.value : null; }
// ```
private fun solidColorOf(brush: Brush?): Color? = (brush as? SolidColor)?.value

// What: `@Composable fun TextInput(state, modifier)` draws one generated `TextInput` element with the real text field.
// Why: generated screens call this view for every written `TextInput`, after their bindings have written the state.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TextInput(state: TextInputState, modifier = Modifier, accessibleWrapper = undefined) {
//   syncPropsToField(state);
//   SlintTextInput(state.field, modifier.fillMaxSize().slintOpacity(state).slintTestTag(state), wrapperSemantics);
// }
// ```
@Composable
fun TextInput(
    // The field state the generated bindings and callbacks use.
    state: TextInputState,
    // The written geometry, opacity and test tag of the field node.
    modifier: Modifier = Modifier,
    // The wrapper whose role a hidden field speaks, or null when the field speaks for itself.
    accessibleWrapper: ItemState? = null,
) {
    // A hidden text input draws nothing, but it still observes the field's results so losing focus while hidden
    // reaches the generated properties and their changed callbacks.
    val visible = state.visible.value
    // When the field leaves composition while focused, clear the generated has-focus property and run its queued
    // changed handler now, so the focus zone it set does not survive into the next screen drawn in this process.
    DisposableEffect(state) {
        onDispose {
            if (state.hasFocus.value) {
                state.hasFocus.set(false)
                SlintChangeQueue.flush()
            }
        }
    }
    // Read every bound property here so a change recomposes this view and refreshes the support field.
    val text = state.text.value
    val fontSize = state.fontSize.value
    val fontWeight = state.fontWeight.value
    val fontItalic = state.fontItalic.value
    val letterSpacing = state.letterSpacing.value
    val lineHeightFactor = state.lineHeightFactor.value
    val fontFamily = state.fontFamily.value
    val fontVariations = state.fontVariations.value
    val color = state.color.value
    val selectionBackgroundColor = state.selectionBackgroundColor.value
    val selectionForegroundColor = state.selectionForegroundColor.value
    val horizontalAlignment = state.horizontalAlignment.value
    val verticalAlignment = state.verticalAlignment.value
    val wrap = state.wrap.value
    val singleLine = state.singleLine.value
    val readOnly = state.readOnly.value
    val inputType = state.inputType.value
    val plainKeyboard = state.plainKeyboard.value
    val enabled = state.enabled.value
    val accessibleRole = state.accessibleRole.value
    val accessibleLabel = state.accessibleLabel.value
    val accessibleDescription = state.accessibleDescription.value
    val accessibleValue = state.accessibleValue.value
    // A wrapper's authored semantics apply on the editable node, with the field's own text as the value.
    val wrapperSemantics: (SemanticsPropertyReceiver.() -> Unit)? = accessibleWrapper?.let { wrapper ->
        return@let {
            applySlintAccessibility(wrapper, null, includeAccessibleValue = false)
        }
    }
    // Read the field's own observable results so they reach the generated properties and their changed callbacks.
    val innerFocus = state.field.hasFocus
    val innerSelection = state.field.hasSelection
    val innerCursor = state.field.cursorPositionByteOffset
    val innerAnchor = state.field.anchorPositionByteOffset
    val innerPreedit = state.field.preeditText
    // Hand the looks over before the field below is composed: after the composition they would reach the second frame
    // only, and the first would show the field's own defaults. Reading without observation keeps the comparisons from
    // composing this view a second time.
    Snapshot.withoutReadObservation {
        // The real field state that is drawn below.
        val field = state.field
        // Forward every bound property only when its value changed, so no quiet field wakes its readers.
        if (field.visible != visible) field.visible = visible
        if (field.enabled != enabled) field.enabled = enabled
        if (field.readOnly != readOnly) field.readOnly = readOnly
        if (field.singleLine != singleLine) field.singleLine = singleLine
        if (field.wrap != wrap) field.wrap = wrap
        if (field.inputType != inputType) field.inputType = inputType
        if (field.plainKeyboard != plainKeyboard) field.plainKeyboard = plainKeyboard
        if (field.horizontalAlignment != horizontalAlignment) field.horizontalAlignment = horizontalAlignment
        if (field.verticalAlignment != verticalAlignment) field.verticalAlignment = verticalAlignment
        if (field.fontSize != fontSize) field.fontSize = fontSize
        if (field.fontWeight != fontWeight) field.fontWeight = fontWeight
        if (field.fontItalic != fontItalic) field.fontItalic = fontItalic
        if (field.letterSpacing != letterSpacing) field.letterSpacing = letterSpacing
        if (field.lineHeightFactor != lineHeightFactor) field.lineHeightFactor = lineHeightFactor
        if (field.fontFamily != fontFamily) field.fontFamily = fontFamily
        if (field.fontVariations != fontVariations) field.fontVariations = fontVariations
        // The field support takes a colour, while Slint's text colour is a brush.
        val fieldColor = solidColorOf(color)
        if (field.color != fieldColor) field.color = fieldColor
        if (field.selectionBackgroundColor != selectionBackgroundColor) {
            field.selectionBackgroundColor = selectionBackgroundColor
        }
        if (field.selectionForegroundColor != selectionForegroundColor) {
            field.selectionForegroundColor = selectionForegroundColor
        }
        if (field.accessibleRole != accessibleRole) field.accessibleRole = accessibleRole
        if (field.accessibleLabel != accessibleLabel) field.accessibleLabel = accessibleLabel
        if (field.accessibleDescription != accessibleDescription) {
            field.accessibleDescription = accessibleDescription
        }
        if (field.accessibleValue != accessibleValue) field.accessibleValue = accessibleValue
    }
    // After composition commits, copy the text into the field and the field's results back to the state.
    // An edit of the text moves the cursor and wakes listeners, so it stays out of the composition itself.
    SideEffect {
        // The real field state the results come from.
        val field = state.field
        if (field.text != text) {
            field.text = text
        }
        // Publish focus, selection, byte offsets and preedit text so bindings and changed callbacks see them.
        if (state.hasFocus.value != innerFocus) {
            state.hasFocus.set(innerFocus)
        }
        if (state.hasSelection.value != innerSelection) {
            state.hasSelection.set(innerSelection)
        }
        if (state.cursorPositionByteOffset.value != innerCursor) {
            state.cursorPositionByteOffset.set(innerCursor)
        }
        if (state.anchorPositionByteOffset.value != innerAnchor) {
            state.anchorPositionByteOffset.set(innerAnchor)
        }
        if (state.preeditText.value != innerPreedit) {
            state.preeditText.set(innerPreedit)
        }
    }
    // A hidden text input draws nothing after the sync has run.
    if (!visible) {
        return
    }
    // Draw the real Compose field at the written opacity and test tag inside the placed box.
    SlintTextInput(
        state = state.field,
        modifier = modifier
            .fillMaxSize()
            .slintOpacity(state)
            .slintTestTag(state),
        wrapperSemantics = wrapperSemantics,
    )
}
