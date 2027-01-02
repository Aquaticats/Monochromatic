// What: a Compose text field with the properties and callbacks of Slint's TextInput.
// Why: generated screens read and write Slint's `text`, byte-offset selection and callbacks while Compose
// holds UTF-16 text and an input method; this file converts between the two without losing letters.
package screensonce.runtime

// What: `android.view.KeyEvent` and `android.view.KeyCharacterMap` read the Android hardware key event.
// Why: Slint's key-pressed callback receives a key event before the field edits text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent as AndroidKeyEvent, KeyCharacterMap } from 'android/view';
// ```
import android.view.KeyCharacterMap
import android.view.KeyEvent as AndroidKeyEvent
// What: `androidx.compose.foundation.layout.Box` aligns the field's text vertically inside its box.
// Why: Slint's vertical-alignment places the text at the top, center or bottom of the assigned height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
// What: `BringIntoViewRequester` and `bringIntoViewRequester` ask the enclosing scroll container to reveal a rectangle.
// Why: a focused field re-reveals its caret line when the keyboard shrinks the viewport around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BringIntoViewRequester, bringIntoViewRequester } from '@compose/foundation/relocation';
// ```
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
// What: `androidx.compose.foundation.text.BasicTextField` is Compose's own text field with a state object.
// Why: using the state object keeps the caret, selection and input method composition in one place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BasicTextField } from '@compose/foundation/text';
// ```
import androidx.compose.foundation.text.BasicTextField
// What: `androidx.compose.foundation.text.BasicSecureTextField` is Compose's password field with a state object.
// Why: Slint's password input type masks letters and refuses copy and cut.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BasicSecureTextField } from '@compose/foundation/text';
// ```
import androidx.compose.foundation.text.BasicSecureTextField
// What: `androidx.compose.foundation.text.KeyboardOptions` and `KeyboardActionHandler` configure the keyboard.
// Why: input-type chooses the keyboard type and Enter invokes Slint's accepted callback.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyboardOptions } from '@compose/foundation/text';
// import { KeyboardActionHandler } from '@compose/foundation/text/input';
// ```
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.KeyboardActionHandler
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextObfuscationMode
// What: `androidx.compose.foundation.text.selection.LocalTextSelectionColors` and `TextSelectionColors` set
// the selection drawing colors.
// Why: Slint's selection-background-color and selection-foreground-color are authored in every player field.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextSelectionColors, TextSelectionColors } from '@compose/foundation/text/selection';
// ```
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` supply the app's font and default colors.
// Why: Slint's unset colors fall back to Material 3's defaults.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the remembered requester and the snapshot observer.
// Why: the field's caret and preedit must follow TextFieldState without recomposing the screen around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, DisposableEffect, LaunchedEffect, mutableStateOf, remember, snapshotFlow } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
// What: `androidx.compose.ui.Alignment` and `Modifier` place the field and attach its semantics and keys.
// Why: the field sits in a box with the written vertical alignment and receives focus and key events.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment, Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.focus` requests and clears focus and reports focus changes.
// Why: Slint's `focus()`, `clear-focus()` and `has-focus` property are part of TextInput.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusManager, FocusRequester, focusRequester, onFocusChanged } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
// What: `androidx.compose.ui.graphics.Color` and `SolidColor` hold the text and cursor colors.
// Why: Slint's color is a brush and its default is Material 3's on-surface.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color, SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `Rect` is the caret's rectangle in pixels inside the field, used for the bring-into-view request.
// Why: the enclosing Flickable reveals that rectangle above the keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Rect
// What: `onSizeChanged` reports the field's assigned pixel height.
// Why: the text layout is centered inside the field when the field is taller than its text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onSizeChanged } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onSizeChanged
// What: Compose's key event and key event type are imported under their own names.
// Why: this package also defines Slint's KeyEvent and KeyEventType names.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyEvent as ComposeKeyEvent } from '@compose/ui/input/key';
// import { KeyEventType } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.KeyEvent as ComposeKeyEvent
import androidx.compose.ui.input.key.onPreviewKeyEvent
// What: `androidx.compose.ui.platform` supplies clipboard, focus manager and the screen density.
// Why: copy and paste reach Android's clipboard and the field requests focus from the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ClipboardManager, LocalClipboardManager, LocalFocusManager } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.ClipboardManager
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
// What: `androidx.compose.ui.semantics` attaches the screen-reader name and value to the editable node.
// Why: TalkBack hears it as a field with its label once and its text as the value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clearAndSetSemantics, contentDescription, semantics, stateDescription } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
// What: `androidx.compose.ui.text` types the font, color, span style and UTF-16 text range.
// Why: Slint's font properties become a Compose TextStyle and its byte offsets become a TextRange.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString, SpanStyle, TextRange, TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
// What: `androidx.compose.ui.unit.sp` scales the font size by the system text size.
// Why: Slint's font-size is in logical pixels at 100 percent and follows the device text scale on Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.sp
// What: `kotlin.math.ceil`, `max` and `min` compute layout sizes and selection bounds.
// Why: Slint rounds preferred sizes up and clamps selection ends in order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ceil, max, min } from 'kotlin/math';
// ```
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.min

// What: `enum class InputType` is Slint's `InputType`.
// Why: Slint's TextInput input-type chooses normal, password, number, decimal or search editing.
//
// In TS you'd write (pseudocode):
// ```ts
// enum InputType { Text, Password, Number, Decimal, Search }
// ```
enum class InputType {
    // All characters render normally.
    Text,
    // Characters are masked and cannot be copied or cut.
    Password,
    // Only ASCII digits are accepted.
    Number,
    // A valid decimal number using the locale's separator is accepted.
    Decimal,
    // Normal characters, announced as a search field.
    Search,
}

// What: `enum class HorizontalAlignment` is Slint's `TextHorizontalAlignment`.
// Why: a TextInput's horizontal-alignment property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum HorizontalAlignment { Start, End, Left, Center, Right }
// ```
enum class HorizontalAlignment {
    // Aligned to the reading start edge.
    Start,
    // Aligned to the reading end edge.
    End,
    // Aligned to the left edge.
    Left,
    // Centered.
    Center,
    // Aligned to the right edge.
    Right,
}

// What: `enum class VerticalAlignment` is Slint's `TextVerticalAlignment`.
// Why: a TextInput's vertical-alignment property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum VerticalAlignment { Top, Center, Bottom }
// ```
enum class VerticalAlignment {
    // Aligned to the top edge.
    Top,
    // Centered.
    Center,
    // Aligned to the bottom edge.
    Bottom,
}

// What: `enum class TextWrap` is Slint's `TextWrap`.
// Why: a multi-line TextInput's wrap property holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum TextWrap { NoWrap, WordWrap, CharWrap }
// ```
enum class TextWrap {
    // One line, never wrapping.
    NoWrap,
    // Wrapping at word boundaries.
    WordWrap,
    // Wrapping at any character boundary.
    CharWrap,
}

// What: `enum class EventResult` is Slint's `EventResult`.
// Why: key-pressed and key-released callbacks answer whether the key was handled before the field.
//
// In TS you'd write (pseudocode):
// ```ts
// enum EventResult { Accept, Reject }
// ```
enum class EventResult {
    // The key was handled and must not reach the field.
    Accept,
    // The key was not handled and goes on to the field.
    Reject,
}

// What: `enum class AccessibleRole` is Slint's `AccessibleRole` names a TextInput can author.
// Why: `text-input` is the default role and `none` lets an enclosing element speak the field instead.
//
// In TS you'd write (pseudocode):
// ```ts
// enum AccessibleRole { None, Button, Checkbox, Combobox, Groupbox, Image, List, Slider, Spinbox, Tab, TabList, TabPanel, Text, Table, Tree, ProgressIndicator, TextInput, Switch, ListItem, RadioButton, RadioGroup, WindowTitleBar, Banner, Complementary, ContentInfo, Form, Main, Navigation, Region, Search }
// ```
enum class AccessibleRole {
    // Not announced as its own control.
    None,
    // A button that runs an action.
    Button,
    // A box that can be checked.
    Checkbox,
    // A field with a list of choices.
    Combobox,
    // A group of controls.
    Groupbox,
    // A picture.
    Image,
    // A list of items.
    List,
    // A slider.
    Slider,
    // A box holding a number.
    Spinbox,
    // A tab.
    Tab,
    // The strip of tabs.
    TabList,
    // The content of a tab.
    TabPanel,
    // Plain text.
    Text,
    // A table.
    Table,
    // A tree of items.
    Tree,
    // A progress indicator.
    ProgressIndicator,
    // A text input field.
    TextInput,
    // An on/off switch.
    Switch,
    // One item of a list.
    ListItem,
    // A radio button.
    RadioButton,
    // A group of radio buttons.
    RadioGroup,
    // The window's title bar.
    WindowTitleBar,
    // A banner.
    Banner,
    // Complementary content.
    Complementary,
    // Informational content.
    ContentInfo,
    // A form.
    Form,
    // The main content.
    Main,
    // Navigation content.
    Navigation,
    // A region.
    Region,
    // Search content.
    Search,
}

// What: `data class KeyboardModifiers` is Slint's `KeyboardModifiers` struct.
// Why: key callbacks read control, meta, alt and shift to pass shortcuts on.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeyboardModifiers = { alt: boolean; control: boolean; shift: boolean; meta: boolean };
// ```
data class KeyboardModifiers(
    // Alt was held.
    val alt: Boolean = false,
    // Control (or Command on macOS) was held.
    val control: Boolean = false,
    // Shift was held.
    val shift: Boolean = false,
    // Meta (or Control on macOS) was held.
    val meta: Boolean = false,
)

// What: `data class KeyEvent` is Slint's `KeyEvent` struct.
// Why: Slint's key_pressed callback takes `event.text` (a Key namespace string), modifiers and repeat.
//
// In TS you'd write (pseudocode):
// ```ts
// type KeyEvent = { text: string; modifiers: KeyboardModifiers; repeat: boolean };
// ```
data class KeyEvent(
    // The unicode key text, such as "a", "\n" for Return or "\uF702" for LeftArrow.
    val text: String = "",
    // The active modifier keys.
    val modifiers: KeyboardModifiers = KeyboardModifiers(),
    // True for a held key's repeated press.
    val repeat: Boolean = false,
)

// What: `snapshotOfField(field)` reads one TextFieldState's text, selection and composition.
// Why: one snapshot value lets the observer notice user edits without marking programmatic ones.
//
// In TS you'd write (pseudocode):
// ```ts
// function snapshotOfField(field: TextFieldState): FieldSnapshot { return { fullText: field.text.toString(), selection: field.selection, composition: field.composition }; }
// ```
internal data class FieldSnapshot(
    // The whole text Compose holds, including composing characters.
    val fullText: String,
    // The UTF-16 selection range.
    val selection: TextRange,
    // The composing range, or null when the input method is not composing.
    val composition: TextRange?,
)

// What: `textInputMeasuringText` returns the characters used to measure a field's preferred size.
// Why: Slint measures an empty TextInput as one space and a single-line field without breaks.
//
// In TS you'd write (pseudocode):
// ```ts
// function measuringText(text: String, singleLine: Boolean): string { return text.isEmpty() ? " " : (singleLine ? text.replace('\n', ' ') : text); }
// ```
private fun textInputMeasuringText(
    text: String,
    singleLine: Boolean,
): String {
    if (text.isEmpty()) return " "
    if (singleLine) return text.replace('\n', ' ')
    return text
}

// What: `utf8ByteLengthOfCodePoint(codePoint)` gives one Unicode code point's UTF-8 byte count.
// Why: Slint counts cursor bytes in UTF-8 while Compose counts UTF-16 units.
//
// In TS you'd write (pseudocode):
// ```ts
// function utf8Length(cp: number): number { return cp <= 0x7f ? 1 : cp <= 0x7ff ? 2 : cp <= 0xffff ? 3 : 4; }
// ```
private fun utf8ByteLengthOfCodePoint(codePoint: Int): Int = when {
    codePoint <= 0x7F -> 1
    codePoint <= 0x7FF -> 2
    codePoint <= 0xFFFF -> 3
    else -> 4
}

// What: `utf8ByteOffsetToUtf16Index(text, byteOffset)` turns a Slint byte offset into a Compose index.
// Why: an offset inside a code point rounds forward to that code point's end, as Slint does.
//
// In TS you'd write (pseudocode):
// ```ts
// function byteToIndex(text: string, byteOffset: number): number { let bytes = 0; for (let i=0;i<text.length;) { const cp=text.codePointAt(i)!; const n=cp>0xffff?2:1; const b=utf8Len(cp); if (bytes+b >= byteOffset) return i+n; bytes+=b; i+=n; } return text.length; }
// ```
internal fun utf8ByteOffsetToUtf16Index(
    text: String,
    byteOffset: Int,
): Int {
    if (byteOffset <= 0) return 0
    var bytes = 0
    var index = 0
    while (index < text.length) {
        val codePoint = text.codePointAt(index)
        val charCount = Character.charCount(codePoint)
        val byteCount = utf8ByteLengthOfCodePoint(codePoint)
        if (bytes + byteCount >= byteOffset) {
            return index + charCount
        }
        bytes += byteCount
        index += charCount
    }
    return text.length
}

// What: `utf16IndexToUtf8ByteOffset(text, index)` turns a Compose index into a Slint byte offset.
// Why: callback arguments and the cursor/anchor properties report Slint's UTF-8 byte offsets.
//
// In TS you'd write (pseudocode):
// ```ts
// function indexToByte(text: string, index: number): number { let bytes=0; let i=0; const end=Math.max(0,Math.min(index,text.length)); while (i < end) { const cp=text.codePointAt(i)!; const n=cp>0xffff?2:1; if (i+n > end) break; bytes += utf8Len(cp); i += n; } return bytes; }
// ```
internal fun utf16IndexToUtf8ByteOffset(
    text: String,
    index: Int,
): Int {
    val end = index.coerceIn(0, text.length)
    var bytes = 0
    var cursor = 0
    while (cursor < end) {
        val codePoint = text.codePointAt(cursor)
        val charCount = Character.charCount(codePoint)
        if (cursor + charCount > end) break
        bytes += utf8ByteLengthOfCodePoint(codePoint)
        cursor += charCount
    }
    return bytes
}

// What: `clampedUtf8ByteOffset(text, offset)` clamps a byte offset to a valid character boundary.
// Why: an out-of-range byte offset clamps to the end and an offset inside a character rounds to its end.
//
// In TS you'd write (pseudocode):
// ```ts
// function clampedByteOffset(text: string, offset: number): number { const index = byteToIndex(text, offset); return indexToByte(text, index); }
// ```
private fun clampedUtf8ByteOffset(
    text: String,
    offset: Int,
): Int = utf16IndexToUtf8ByteOffset(text, utf8ByteOffsetToUtf16Index(text, offset))

// What: `safeUtf16Boundary(text, index)` moves an index off the middle of a surrogate pair.
// Why: inserting preedit text into a replacement must not split an emoji.
//
// In TS you'd write (pseudocode):
// ```ts
// function safeBoundary(text: string, index: number): number { const i = Math.max(0, Math.min(index, text.length)); return (i > 0 && i < text.length && /[\ud800-\udbff]/.test(text[i-1]) && /[\udc00-\udfff]/.test(text[i])) ? i - 1 : i; }
// ```
private fun safeUtf16Boundary(
    text: String,
    index: Int,
): Int {
    val clamped = index.coerceIn(0, text.length)
    if (clamped > 0 && clamped < text.length &&
        text[clamped - 1].isHighSurrogate() && text[clamped].isLowSurrogate()
    ) {
        return clamped - 1
    }
    return clamped
}

// What: `textInputInfoH(metrics, state...)` is a TextInput's horizontal layout budget.
// Why: Slint sizes a text field from its text, using "*" for empty text and no wrap for preferred width.
//
// In TS you'd write (pseudocode):
// ```ts
// function textInputInfoH(metrics, text, fontSize, fontWeight=400, letterSpacing=0, singleLine=true, wrap=NoWrap): LayoutInfo
// ```
fun textInputInfoH(
    metrics: SlintTextMetrics,
    text: String,
    fontSize: Float,
    fontWeight: Int = 400,
    letterSpacing: Float = 0f,
    singleLine: Boolean = true,
    wrap: TextWrap = TextWrap.NoWrap,
    fontFamily: FontFamily? = null,
): LayoutInfo {
    val shown = textInputMeasuringText(text, singleLine)
    val style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontFamily = fontFamily)
    var widest = 0f
    val lines = if (singleLine) listOf(shown) else shown.split('\n')
    for (line in lines) {
        val measured = metrics.measurer.measure(
            text = line,
            style = style,
            overflow = androidx.compose.ui.text.style.TextOverflow.Clip,
            softWrap = false,
            maxLines = 1,
            density = metrics.density,
        )
        val width = measured.size.width.toFloat() / metrics.density.density
        if (width > widest) widest = width
    }
    val preferred = ceil(widest)
    val minimum = if (singleLine || wrap == TextWrap.NoWrap) preferred else 0f
    return LayoutInfo(
        min = minimum,
        preferred = preferred,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
}

// What: `textInputInfoV(metrics, text, fontSize, assignedWidth...)` is a TextInput's vertical budget at a width.
// Why: a wrapped multi-line field's height depends on the width its parent solved.
//
// In TS you'd write (pseudocode):
// ```ts
// function textInputInfoV(metrics, text, fontSize, assignedWidth, fontWeight=400, letterSpacing=0, singleLine=true, wrap=NoWrap): LayoutInfo
// ```
fun textInputInfoV(
    metrics: SlintTextMetrics,
    text: String,
    fontSize: Float,
    assignedWidth: Float,
    fontWeight: Int = 400,
    letterSpacing: Float = 0f,
    lineHeightFactor: Float = 1f,
    singleLine: Boolean = true,
    wrap: TextWrap = TextWrap.NoWrap,
    fontFamily: FontFamily? = null,
): LayoutInfo {
    val shown = textInputMeasuringText(text, singleLine)
    val style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontFamily = fontFamily, lineHeightFactor = lineHeightFactor)
    val softWrap = !singleLine && wrap != TextWrap.NoWrap
    val constraints = if (softWrap && assignedWidth.isFinite() && assignedWidth >= 0f) {
        androidx.compose.ui.unit.Constraints(maxWidth = (assignedWidth * metrics.density.density).toInt())
    } else {
        androidx.compose.ui.unit.Constraints()
    }
    val measured = metrics.measurer.measure(
        text = shown,
        style = style,
        overflow = androidx.compose.ui.text.style.TextOverflow.Clip,
        softWrap = softWrap,
        maxLines = if (singleLine) 1 else Int.MAX_VALUE,
        constraints = constraints,
        density = metrics.density,
    )
    // Compose's whole-pixel height of the laid-out lines.
    val measuredHeight = measured.size.height.toFloat() / metrics.density.density
    // Slint's fractional line height for the field's font times its laid-out line count, before ceiling.
    val resolvedFactor = if (!lineHeightFactor.isFinite() || lineHeightFactor < 0f) 1f else lineHeightFactor
    val fractionalHeight = metrics.naturalLineHeight(fontSize, fontWeight, false, fontFamily, resolvedFactor) * measured.lineCount
    // The field's height in logical pixels, ceiled as Slint ceils its whole paragraph line box and keeping a taller fallback line room.
    val height = if (resolvedFactor == 0f) {
        0f
    } else if (resolvedFactor == 1f) {
        maxOf(measuredHeight, wholePixelsUp(fractionalHeight))
    } else {
        wholePixelsUp(fractionalHeight)
    }
    return LayoutInfo(
        min = height,
        preferred = height,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
}

// What: `class SlintTextInputSource` exposes one TextInputState as a pure layout-info source.
// Why: a box or flexbox cell asks it for `infoH` and `infoV` before measuring, as it does for SlintText.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTextInputSource implements SlintLayoutInfoSource { constructor(metrics, state) {} infoH(h) {} infoV(w) {} }
// ```
class SlintTextInputSource(
    // The text measurer, density and inherited font style.
    private val metrics: SlintTextMetrics,
    // The field state whose text and font the info comes from.
    private val state: SlintTextInputState,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` returns the field's horizontal budget.
    // Why: a horizontal layout asks it before assigning widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?): LayoutInfo { return this.state.infoH(this.metrics, ownHeight); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo = state.infoH(metrics, ownHeight)

    // What: `override fun infoV(assignedWidth)` returns the field's vertical budget at the assigned width.
    // Why: wrapped text's height comes from that width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return this.state.infoV(this.metrics, assignedWidth); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo = state.infoV(metrics, assignedWidth)
}

// What: `SlintTextInputState` holds one TextInput's properties, Compose TextFieldState, selection offsets and callbacks.
// Why: generated code writes properties and callbacks on one state object while Compose edits the underlying field.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTextInputState { ... }
// ```
@Stable
// What: `@Suppress("DEPRECATION")` keeps Compose's deprecated clipboard manager out of compiler warnings.
// Why: the field still copies, cuts and pastes synchronously; the replacement Clipboard API is suspend.
@Suppress("DEPRECATION")
class SlintTextInputState(
    // The initial text the field shows.
    initialText: String = "",
) {
    // What: `internal val fieldState` is Compose's own text field state object.
    // Why: its state owns the text, caret, selection and input method composition on Android.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fieldState = new TextFieldState(initialText, TextRange(0));
    // ```
    internal val fieldState = TextFieldState(
        initialText = initialText,
        initialSelection = TextRange(0),
    )

    // The last snapshot already reflected into the Slint properties.
    private var lastSnapshot = FieldSnapshot(
        fieldState.text.toString(),
        fieldState.selection,
        fieldState.composition,
    )
    // The UTF-16 caret index last reflected into cursor-position-byte-offset.
    private var lastCursorIndexFull = 0
    // The UTF-16 anchor index last reflected into anchor-position-byte-offset.
    private var lastAnchorIndexFull = 0
    // The committed text, without the characters the input method is still composing.
    private var committedText by mutableStateOf(initialText)
    // The characters currently being composed by the input method.
    private var preedit by mutableStateOf("")
    // The caret's UTF-8 byte offset in the committed text.
    private var cursorByte by mutableStateOf(0)
    // The selection anchor's UTF-8 byte offset in the committed text.
    private var anchorByte by mutableStateOf(0)
    // Whether the field currently holds keyboard focus.
    private var focused by mutableStateOf(false)
    // A token changed when focus is requested before the composition attaches.
    internal var focusRequestToken by mutableStateOf(0)
        private set

    // The focus requester attached by the composable, or null before composition.
    private var focusRequester: FocusRequester? = null
    // The focus manager attached by the composable, for clear-focus.
    private var focusManager: FocusManager? = null
    // The clipboard manager attached by the composable, for copy and paste.
    private var clipboardManager: ClipboardManager? = null
    // The current text layout provider captured from the field's layout callback, or null before layout.
    internal var textLayoutResult: (() -> TextLayoutResult?)? = null

    // What: `var text` reads or writes Slint's text property.
    // Why: reading gives committed text without preedit; writing follows Slint's clamp-and-keep-selection rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get text() { return this.committedText; }
    // set text(value) { this.setExternalText(value); }
    // ```
    var text: String
        get() = committedText
        set(value) {
            setExternalText(value)
        }

    // What: `val preeditText` is Slint's preedit-text property.
    // Why: a listener or host reads what the input method is still composing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get preeditText() { return this.preedit; }
    // ```
    val preeditText: String
        get() = preedit

    // What: `val cursorPositionByteOffset` is Slint's cursor-position-byte-offset property.
    // Why: the template editor reports the caret as a UTF-8 byte offset into text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get cursorPositionByteOffset() { return this.cursorByte; }
    // ```
    val cursorPositionByteOffset: Int
        get() = cursorByte

    // What: `val anchorPositionByteOffset` is Slint's anchor-position-byte-offset property.
    // Why: the template editor reports the selection anchor as a UTF-8 byte offset into text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get anchorPositionByteOffset() { return this.anchorByte; }
    // ```
    val anchorPositionByteOffset: Int
        get() = anchorByte

    // What: `val hasFocus` is Slint's has-focus property.
    // Why: the player shows its focus ring and sets its key zone from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get hasFocus() { return this.focused; }
    // ```
    val hasFocus: Boolean
        get() = focused

    // What: `val hasSelection` tells whether any text is selected.
    // Why: Slint exposes has-selection for callers and tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get hasSelection() { return this.cursorByte !== this.anchorByte; }
    // ```
    val hasSelection: Boolean
        get() = cursorByte != anchorByte

    // Whether the field is drawn, focusable and spoken.
    var visible: Boolean by mutableStateOf(true)
    // Whether the field accepts focus, keys and touches.
    var enabled: Boolean by mutableStateOf(true)
    // Whether editing is closed while selecting stays possible.
    var readOnly: Boolean by mutableStateOf(false)
    // Whether text stays on one line.
    var singleLine: Boolean by mutableStateOf(true)
    // How multi-line text wraps.
    var wrap: TextWrap by mutableStateOf(TextWrap.NoWrap)
    // What kind of keyboard and filtering the field uses.
    var inputType: InputType by mutableStateOf(InputType.Text)
    // Whether the keyboard leaves the text as typed, with no suggestions or auto-capitalisation.
    var plainKeyboard: Boolean by mutableStateOf(false)
    // Horizontal alignment of the text inside the field.
    var horizontalAlignment: HorizontalAlignment by mutableStateOf(HorizontalAlignment.Start)
    // Vertical alignment of the text inside the field.
    var verticalAlignment: VerticalAlignment by mutableStateOf(VerticalAlignment.Top)
    // Font size in sp at the default text scale.
    var fontSize: Float by mutableStateOf(14f)
    // Font weight from 100 to 900.
    var fontWeight: Int by mutableStateOf(400)
    // Whether the text is italic.
    var fontItalic: Boolean by mutableStateOf(false)
    // Extra spacing between letters in sp.
    var letterSpacing: Float by mutableStateOf(0f)
    // Slint's line-height factor of the field's font, one for its natural line height.
    var lineHeightFactor: Float by mutableStateOf(1f)
    // The written font family name, empty to use the enclosing window default.
    var fontFamily: String by mutableStateOf("")
    // The written font variation settings, empty to use the enclosing window default.
    var fontVariations: List<String> by mutableStateOf(emptyList())
    // The host-resolved family with its variation axes, installed by the composable.
    // It is observed, so a size kept from before it arrived is worked out again.
    var resolvedFontFamily: FontFamily? by mutableStateOf(null)
    // Text color, or null for Material 3's on-surface color.
    var color: Color? by mutableStateOf(null)
    // Selection background color, or null for Material 3's primary color.
    var selectionBackgroundColor: Color? by mutableStateOf(null)
    // Selection foreground color, or null for Material 3's on-primary color.
    var selectionForegroundColor: Color? by mutableStateOf(null)
    // Screen-reader role, or null for the default text-input role.
    var accessibleRole: AccessibleRole? by mutableStateOf(null)
    // Screen-reader name.
    var accessibleLabel: String? by mutableStateOf(null)
    // Screen-reader description.
    var accessibleDescription: String? by mutableStateOf(null)
    // Screen-reader value override, or null to let the editable text be the value.
    var accessibleValue: String? by mutableStateOf(null)

    // Fires when the user changes the committed text.
    var edited: (() -> Unit)? = null
    // Fires when Enter is pressed on a single-line field or the keyboard's done action runs.
    var accepted: (() -> Unit)? = null
    // Fires for a key press before the field handles it.
    var keyPressed: ((KeyEvent) -> EventResult)? = null
    // Fires for a key release before the field handles it.
    var keyReleased: ((KeyEvent) -> EventResult)? = null

    // What: `fun infoH(metrics, ownHeight)` answers the field's horizontal layout budget.
    // Why: a parent layout sizes the field from its text without measuring Compose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoH(metrics, ownHeight = NaN): LayoutInfo { return textInputInfoH(metrics, this.text, this.fontSize, this.fontWeight, this.letterSpacing, this.singleLine, this.wrap); }
    // ```
    fun infoH(
        metrics: SlintTextMetrics,
        ownHeight: Float = Float.NaN,
    ): LayoutInfo = textInputInfoH(
        metrics = metrics,
        text = text,
        fontSize = fontSize,
        fontWeight = fontWeight,
        letterSpacing = letterSpacing,
        singleLine = singleLine,
        wrap = wrap,
        // The metrics resolve the written family themselves, so a measurement before the field's composable
        // ran still uses the drawn font.
        fontFamily = resolvedFontFamily ?: metrics.fontFamilyResolver(fontFamily, fontVariations),
    )

    // What: `fun infoV(metrics, assignedWidth)` answers the field's vertical layout budget at a width.
    // Why: a wrapped multi-line field's height comes from the solved width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(metrics, assignedWidth): LayoutInfo { return textInputInfoV(metrics, this.text, this.fontSize, assignedWidth, this.fontWeight, this.letterSpacing, this.singleLine, this.wrap); }
    // ```
    fun infoV(
        metrics: SlintTextMetrics,
        assignedWidth: Float,
    ): LayoutInfo = textInputInfoV(
        metrics = metrics,
        text = text,
        fontSize = fontSize,
        assignedWidth = assignedWidth,
        fontWeight = fontWeight,
        letterSpacing = letterSpacing,
        lineHeightFactor = lineHeightFactor,
        singleLine = singleLine,
        wrap = wrap,
        // The metrics resolve the written family themselves, as in `infoH` above.
        fontFamily = resolvedFontFamily ?: metrics.fontFamilyResolver(fontFamily, fontVariations),
    )

    // What: `internal fun attach(...)` stores the composition's requester, focus manager and clipboard manager.
    // Why: focus, clear-focus, copy and paste act on the Android objects the composable owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attach(requester, manager, clipboard) { this.focusRequester = requester; this.focusManager = manager; this.clipboardManager = clipboard; }
    // ```
    internal fun attach(
        requester: FocusRequester,
        manager: FocusManager,
        clipboard: ClipboardManager,
    ) {
        focusRequester = requester
        focusManager = manager
        clipboardManager = clipboard
    }

    // What: `internal fun detach()` forgets the composition's objects when the field leaves composition.
    // Why: a later focus request must wait for the next composition instead of calling a stale requester.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // detach() { this.focusRequester = null; this.focusManager = null; this.clipboardManager = null; this.focused = false; }
    // ```
    internal fun detach() {
        focusRequester = null
        focusManager = null
        clipboardManager = null
        focused = false
    }

    // What: `internal fun updateFocus(value)` records whether the field holds focus.
    // Why: has-focus is read by focus rings and key zones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updateFocus(value: boolean) { this.focused = value; }
    // ```
    internal fun updateFocus(value: Boolean) {
        focused = value
    }

    // What: `fun focus()` focuses the field and asks for the keyboard.
    // Why: Slint's focus() is called by number stepper, template editor, search and return-to-field logic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // focus() { try { this.focusRequester?.requestFocus(); } catch { this.focusRequestToken++; } }
    // ```
    fun focus() {
        val requester = focusRequester
        if (requester != null) {
            try {
                requester.requestFocus()
                return
            } catch (_: IllegalStateException) {
                // The requester is not attached to a composition yet; retry when one attaches.
            }
        }
        focusRequestToken += 1
    }

    // What: `fun clearFocus()` removes keyboard focus when the field holds it.
    // Why: Slint's clear-focus() is part of TextInput's focus handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clearFocus() { this.focusManager?.clearFocus(); }
    // ```
    fun clearFocus() {
        focusManager?.clearFocus()
    }

    // What: `internal fun handleFieldSnapshot(snapshot)` processes a user edit or selection move from Compose.
    // Why: TextFieldState has no edited callback; the observer turns a changed snapshot into Slint properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // handleFieldSnapshot(snapshot) { if (snapshot === this.lastSnapshot) return; const old = this.committedText; this.applyObserved(snapshot); if (this.committedText !== old) this.edited?.(); }
    // ```
    internal fun handleFieldSnapshot(snapshot: FieldSnapshot) {
        if (snapshot == lastSnapshot) return
        val previousCommitted = committedText
        applyObservedSnapshot(snapshot)
        if (committedText != previousCommitted) {
            edited?.invoke()
        }
    }

    // What: `private fun applyObservedSnapshot(snapshot)` reflects Compose's selection and composition into Slint properties.
    // Why: the cursor and anchor byte offsets must follow every user edit, including composition changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private applyObserved(snapshot) { ... derive cursor/anchor indexes and byte offsets ... }
    // ```
    private fun applyObservedSnapshot(snapshot: FieldSnapshot) {
        val selection = snapshot.selection
        val selectionStart = selection.min
        val selectionEnd = selection.max
        var cursorIndex: Int
        var anchorIndex: Int
        if (selectionStart == selectionEnd) {
            cursorIndex = selectionStart
            anchorIndex = selectionStart
        } else if (selectionSameAsLast(selection)) {
            cursorIndex = lastCursorIndexFull.coerceIn(0, snapshot.fullText.length)
            anchorIndex = lastAnchorIndexFull.coerceIn(0, snapshot.fullText.length)
        } else {
            val oldSelection = lastSnapshot.selection
            if (oldSelection.min == oldSelection.max) {
                val oldPoint = lastCursorIndexFull
                if (selectionStart == oldPoint) {
                    anchorIndex = oldPoint
                    cursorIndex = selectionEnd
                } else if (selectionEnd == oldPoint) {
                    anchorIndex = oldPoint
                    cursorIndex = selectionStart
                } else {
                    anchorIndex = selectionStart
                    cursorIndex = selectionEnd
                }
            } else if (lastCursorIndexFull <= lastAnchorIndexFull) {
                if (selectionEnd == lastAnchorIndexFull) {
                    anchorIndex = lastAnchorIndexFull
                    cursorIndex = selectionStart
                } else if (selectionStart == lastAnchorIndexFull) {
                    anchorIndex = lastAnchorIndexFull
                    cursorIndex = selectionEnd
                } else {
                    anchorIndex = selectionEnd
                    cursorIndex = selectionStart
                }
            } else {
                if (selectionStart == lastAnchorIndexFull) {
                    anchorIndex = lastAnchorIndexFull
                    cursorIndex = selectionEnd
                } else if (selectionEnd == lastAnchorIndexFull) {
                    anchorIndex = lastAnchorIndexFull
                    cursorIndex = selectionStart
                } else {
                    anchorIndex = selectionStart
                    cursorIndex = selectionEnd
                }
            }
        }
        val composition = snapshot.composition
        val committed: String
        val composing: String
        if (composition != null && composition.min < composition.max) {
            val start = composition.min.coerceIn(0, snapshot.fullText.length)
            val end = composition.max.coerceIn(start, snapshot.fullText.length)
            committed = snapshot.fullText.removeRange(start, end)
            composing = snapshot.fullText.substring(start, end)
            cursorIndex = fullIndexToCommittedIndex(cursorIndex, start, end)
            anchorIndex = fullIndexToCommittedIndex(anchorIndex, start, end)
        } else {
            committed = snapshot.fullText
            composing = ""
        }
        val safeCursor = cursorIndex.coerceIn(0, committed.length)
        val safeAnchor = anchorIndex.coerceIn(0, committed.length)
        committedText = committed
        preedit = composing
        cursorByte = utf16IndexToUtf8ByteOffset(committed, safeCursor)
        anchorByte = utf16IndexToUtf8ByteOffset(committed, safeAnchor)
        lastCursorIndexFull = cursorIndex.coerceIn(0, snapshot.fullText.length)
        lastAnchorIndexFull = anchorIndex.coerceIn(0, snapshot.fullText.length)
        lastSnapshot = snapshot
    }

    // What: `private fun selectionSameAsLast(selection)` checks whether only text or style changed.
    // Why: keeping the selection direction when a keystroke leaves the range equal avoids flipping caret ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private selectionSameAsLast(selection) { return selection.min === this.lastSnapshot.selection.min && selection.max === this.lastSnapshot.selection.max; }
    // ```
    private fun selectionSameAsLast(selection: TextRange): Boolean =
        selection.min == lastSnapshot.selection.min && selection.max == lastSnapshot.selection.max

    // What: `private fun fullIndexToCommittedIndex(index, start, end)` maps an index across a composing range.
    // Why: cursor offsets in Slint count bytes of committed text, not composing characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function fullToCommitted(i, start, end) { return i <= start ? i : i >= end ? i - (end - start) : start; }
    // ```
    private fun fullIndexToCommittedIndex(
        index: Int,
        compositionStart: Int,
        compositionEnd: Int,
    ): Int = when {
        index <= compositionStart -> index
        index >= compositionEnd -> index - (compositionEnd - compositionStart)
        else -> compositionStart
    }

    // What: `private fun readSnapshot()` reads the current Compose field text, selection and composition.
    // Why: programmatic writes synchronize Slint's properties from the exact state Compose now holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readSnapshot(): FieldSnapshot { return { fullText: this.fieldState.text.toString(), selection: this.fieldState.selection, composition: this.fieldState.composition }; }
    // ```
    private fun readSnapshot(): FieldSnapshot = FieldSnapshot(
        fieldState.text.toString(),
        fieldState.selection,
        fieldState.composition,
    )

    // What: `private fun setExternalText(value)` applies a host write to Slint's text property.
    // Why: a host write must keep a composing keyboard's letters and clamp offsets as Slint does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private setExternalText(value) { const snap = this.readSnapshot(); if (snap.composition) { const committed = ...; if (value === committed) return; const preedit = ...; const combined = insertAt(value, preedit, snap.composition.min); this.replaceAllText(combined, this.cursorByte, this.anchorByte, false); } else if (value !== snap.fullText) this.replaceAllText(value, this.cursorByte, this.anchorByte, false); }
    // ```
    private fun setExternalText(value: String) {
        val snapshot = readSnapshot()
        val composition = snapshot.composition
        if (composition != null && composition.min < composition.max) {
            val start = composition.min.coerceIn(0, snapshot.fullText.length)
            val end = composition.max.coerceIn(start, snapshot.fullText.length)
            val committed = snapshot.fullText.removeRange(start, end)
            if (value == committed) return
            val composing = snapshot.fullText.substring(start, end)
            val insertAt = safeUtf16Boundary(value, start)
            val combined = value.substring(0, insertAt) + composing + value.substring(insertAt)
            replaceAllText(combined, cursorByte, anchorByte, notifyEdit = false)
        } else {
            if (value == snapshot.fullText) return
            replaceAllText(value, cursorByte, anchorByte, notifyEdit = false)
        }
    }

    // What: `private fun replaceAllText(newText, desiredCursorByte, desiredAnchorByte, notifyEdit)` writes a whole new text.
    // Why: external writes, paste and cut all replace the text and keep the selection at clamped byte offsets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private replaceAllText(newText, cursorB, anchorB, notifyEdit) { ... clamp bytes to newText, convert to UTF-16, edit fieldState, sync properties ... }
    // ```
    private fun replaceAllText(
        newText: String,
        desiredCursorByte: Int,
        desiredAnchorByte: Int,
        notifyEdit: Boolean,
    ) {
        val oldCommitted = committedText
        val clampedCursor = clampedUtf8ByteOffset(newText, desiredCursorByte)
        val clampedAnchor = clampedUtf8ByteOffset(newText, desiredAnchorByte)
        val cursorIndex = utf8ByteOffsetToUtf16Index(newText, clampedCursor)
        val anchorIndex = utf8ByteOffsetToUtf16Index(newText, clampedAnchor)
        val rangeStart = min(cursorIndex, anchorIndex)
        val rangeEnd = max(cursorIndex, anchorIndex)
        fieldState.edit {
            replace(0, length, newText)
            selection = TextRange(rangeStart, rangeEnd)
        }
        val snapshot = readSnapshot()
        lastSnapshot = snapshot
        lastCursorIndexFull = cursorIndex
        lastAnchorIndexFull = anchorIndex
        committedText = newText
        preedit = ""
        cursorByte = clampedCursor
        anchorByte = clampedAnchor
        if (notifyEdit && newText != oldCommitted) {
            edited?.invoke()
        }
    }

    // What: `fun setSelectionOffsets(anchor, focus)` selects text between two UTF-8 byte offsets.
    // Why: the number stepper selects all or places the caret; the template editor's host moves the selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setSelectionOffsets(anchor, focus) { const text = this.text; const a = clampedByteOffset(text, anchor); const f = clampedByteOffset(text, focus); ... fieldState.edit { selection = TextRange(min,max) }; ... }
    // ```
    fun setSelectionOffsets(
        anchor: Int,
        focus: Int,
    ) {
        val committed = committedText
        val clampedAnchor = clampedUtf8ByteOffset(committed, anchor)
        val clampedFocus = clampedUtf8ByteOffset(committed, focus)
        val anchorIndex = utf8ByteOffsetToUtf16Index(committed, clampedAnchor)
        val focusIndex = utf8ByteOffsetToUtf16Index(committed, clampedFocus)
        val snapshot = readSnapshot()
        val composition = snapshot.composition
        val preeditLength = if (composition != null) composition.max - composition.min else 0
        val compositionStart = composition?.min ?: Int.MAX_VALUE
        fun fullIndex(committedIndex: Int): Int =
            if (composition == null) committedIndex
            else if (committedIndex <= compositionStart) committedIndex
            else committedIndex + preeditLength
        val anchorFull = fullIndex(anchorIndex)
        val focusFull = fullIndex(focusIndex)
        fieldState.edit {
            selection = TextRange(min(anchorFull, focusFull), max(anchorFull, focusFull))
        }
        val newSnapshot = readSnapshot()
        lastSnapshot = newSnapshot
        lastCursorIndexFull = focusFull
        lastAnchorIndexFull = anchorFull
        cursorByte = clampedFocus
        anchorByte = clampedAnchor
    }

    // What: `fun selectAll()` selects all committed text.
    // Why: Slint's select-all() is called when the number stepper starts editing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // selectAll() { this.setSelectionOffsets(0, utf8ByteLength(this.text)); }
    // ```
    fun selectAll() {
        val totalBytes = utf16IndexToUtf8ByteOffset(committedText, committedText.length)
        setSelectionOffsets(0, totalBytes)
    }

    // What: `fun clearSelection()` collapses the selection at the caret.
    // Why: Slint's clear-selection() keeps the caret where it was and removes the selected range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clearSelection() { this.setSelectionOffsets(this.cursorByte, this.cursorByte); }
    // ```
    fun clearSelection() {
        setSelectionOffsets(cursorByte, cursorByte)
    }

    // What: `fun copy()` puts the selected committed text on the clipboard.
    // Why: Slint's copy() is part of TextInput; a password field never copies its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copy() { if (this.inputType === Password) return; const text = this.text; const a = byteToIndex(text, this.anchorByte); const c = byteToIndex(text, this.cursorByte); if (a === c) return; this.clipboardManager?.setText(new AnnotatedString(text.slice(Math.min(a,c), Math.max(a,c)))); }
    // ```
    fun copy() {
        if (inputType == InputType.Password) return
        val committed = committedText
        val anchorIndex = utf8ByteOffsetToUtf16Index(committed, anchorByte)
        val cursorIndex = utf8ByteOffsetToUtf16Index(committed, cursorByte)
        val start = min(anchorIndex, cursorIndex)
        val end = max(anchorIndex, cursorIndex)
        if (start == end) return
        clipboardManager?.setText(AnnotatedString(committed.substring(start, end)))
    }

    // What: `fun cut()` copies the selection and removes it.
    // Why: Slint's cut() shares copy's password refusal and fires edited when text changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cut() { if (this.inputType === Password || this.readOnly || !this.enabled) return; ... }
    // ```
    fun cut() {
        if (inputType == InputType.Password || readOnly || !enabled) return
        val committed = committedText
        val anchorIndex = utf8ByteOffsetToUtf16Index(committed, anchorByte)
        val cursorIndex = utf8ByteOffsetToUtf16Index(committed, cursorByte)
        val start = min(anchorIndex, cursorIndex)
        val end = max(anchorIndex, cursorIndex)
        if (start == end) return
        val selected = committed.substring(start, end)
        clipboardManager?.setText(AnnotatedString(selected))
        val newText = committed.removeRange(start, end)
        val newCursorByte = utf16IndexToUtf8ByteOffset(newText, start)
        if (!isValidInputText(inputType, newText)) return
        replaceAllText(newText, newCursorByte, newCursorByte, notifyEdit = true)
    }

    // What: `fun paste()` inserts the clipboard text at the caret.
    // Why: Slint's paste() inserts at the selection and fires edited like a user change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // paste() { if (!this.enabled || this.readOnly) return; const pasted = this.clipboardManager?.getText()?.text ?: return; const text = this.text; ... replaceAllText(newText, cursorByte, cursorByte, true); }
    // ```
    fun paste() {
        if (!enabled || readOnly) return
        val pasted = clipboardManager?.getText()?.text ?: return
        if (pasted.isEmpty()) return
        val committed = committedText
        val anchorIndex = utf8ByteOffsetToUtf16Index(committed, anchorByte)
        val cursorIndex = utf8ByteOffsetToUtf16Index(committed, cursorByte)
        val start = min(anchorIndex, cursorIndex)
        val end = max(anchorIndex, cursorIndex)
        val newText = committed.substring(0, start) + pasted + committed.substring(end)
        if (!isValidInputText(inputType, newText)) return
        val newCursorByte = utf16IndexToUtf8ByteOffset(newText, start + pasted.length)
        replaceAllText(newText, newCursorByte, newCursorByte, notifyEdit = true)
    }
}

// What: `isValidInputText(type, text)` tests whether a whole candidate text is allowed by Slint's input-type.
// Why: number accepts digits only and decimal accepts a valid number, the bare decimal point or the bare minus.
//
// In TS you'd write (pseudocode):
// ```ts
// function isValid(type: InputType, text: string): boolean
// ```
private fun isValidInputText(
    type: InputType,
    text: String,
): Boolean = when (type) {
    InputType.Number -> text.all { it in '0'..'9' }
    InputType.Decimal -> {
        if (text.isEmpty() || text == "." || text == "-") {
            true
        } else {
            val allowed = text.all { it in '0'..'9' || it == '.' || it == '-' }
            val minusOk = text.indexOf('-') <= 0 && text.count { it == '-' } <= 1
            val dotOk = text.count { it == '.' } <= 1
            allowed && minusOk && dotOk && text.toDoubleOrNull() != null
        }
    }
    else -> true
}

// What: `slintKeyTextFromAndroid(event)` maps an Android key event to Slint's Key namespace text.
// Why: Slint's key-pressed callback compares event.text with Key.Return, Key.LeftArrow and so on.
//
// In TS you'd write (pseudocode):
// ```ts
// function androidKeyText(e: AndroidKeyEvent): string { switch (e.keyCode) { ... } }
// ```
private fun slintKeyTextFromAndroid(event: AndroidKeyEvent): String {
    val keyCode = event.keyCode
    val shift = event.isShiftPressed
    when (keyCode) {
        AndroidKeyEvent.KEYCODE_ENTER, AndroidKeyEvent.KEYCODE_NUMPAD_ENTER -> return "\n"
        AndroidKeyEvent.KEYCODE_DEL -> return "\u0008"
        AndroidKeyEvent.KEYCODE_FORWARD_DEL -> return "\u007f"
        AndroidKeyEvent.KEYCODE_ESCAPE -> return "\u001b"
        AndroidKeyEvent.KEYCODE_TAB -> return if (shift) "\u0019" else "\u0009"
        AndroidKeyEvent.KEYCODE_DPAD_LEFT -> return "\uF702"
        AndroidKeyEvent.KEYCODE_DPAD_RIGHT -> return "\uF703"
        AndroidKeyEvent.KEYCODE_DPAD_UP -> return "\uF700"
        AndroidKeyEvent.KEYCODE_DPAD_DOWN -> return "\uF701"
        AndroidKeyEvent.KEYCODE_MOVE_HOME -> return "\uF729"
        AndroidKeyEvent.KEYCODE_MOVE_END -> return "\uF72B"
        AndroidKeyEvent.KEYCODE_PAGE_UP -> return "\uF72C"
        AndroidKeyEvent.KEYCODE_PAGE_DOWN -> return "\uF72D"
        AndroidKeyEvent.KEYCODE_INSERT -> return "\uF727"
        AndroidKeyEvent.KEYCODE_MENU -> return "\uF735"
        AndroidKeyEvent.KEYCODE_SPACE -> return " "
        AndroidKeyEvent.KEYCODE_BACK -> return "\uF748"
        AndroidKeyEvent.KEYCODE_SHIFT_LEFT -> return SlintKey.Shift
        AndroidKeyEvent.KEYCODE_SHIFT_RIGHT -> return SlintKey.ShiftR
        AndroidKeyEvent.KEYCODE_CTRL_LEFT -> return SlintKey.Control
        AndroidKeyEvent.KEYCODE_CTRL_RIGHT -> return SlintKey.ControlR
        AndroidKeyEvent.KEYCODE_ALT_LEFT -> return SlintKey.Alt
        AndroidKeyEvent.KEYCODE_ALT_RIGHT -> return SlintKey.AltGr
        AndroidKeyEvent.KEYCODE_CAPS_LOCK -> return SlintKey.CapsLock
        AndroidKeyEvent.KEYCODE_META_LEFT -> return SlintKey.Meta
        AndroidKeyEvent.KEYCODE_META_RIGHT -> return SlintKey.MetaR
    }
    val unicode = event.unicodeChar
    if (unicode != 0) {
        return Character.toChars(unicode).concatToString()
    }
    val mapped = KeyCharacterMap.load(event.deviceId).get(keyCode, event.metaState)
    if (mapped != 0) return Character.toChars(mapped).concatToString()
    return ""
}

// What: `toSlintKeyEvent(event)` converts Compose's key event to Slint's KeyEvent record.
// Why: the key-pressed callback reads Slint's text, modifiers and repeat fields.
//
// In TS you'd write (pseudocode):
// ```ts
// function toSlintKeyEvent(event: ComposeKeyEvent): KeyEvent { const native = event.nativeKeyEvent; return { text: androidKeyText(native), modifiers: { alt: native.isAltPressed, control: native.isCtrlPressed, shift: native.isShiftPressed, meta: native.isMetaPressed }, repeat: native.repeatCount > 0 }; }
// ```
private fun toSlintKeyEvent(event: ComposeKeyEvent): KeyEvent {
    val native = event.nativeKeyEvent
    return KeyEvent(
        text = slintKeyTextFromAndroid(native),
        modifiers = KeyboardModifiers(
            alt = native.isAltPressed,
            control = native.isCtrlPressed,
            shift = native.isShiftPressed,
            meta = native.isMetaPressed,
        ),
        repeat = native.repeatCount > 0,
    )
}

// What: `inputTransformationFor(type)` makes an InputTransformation that rejects text the input type forbids.
// Why: Slint's number and decimal input types refuse invalid characters before they enter the text.
//
// In TS you'd write (pseudocode):
// ```ts
// function inputTransformationFor(type: InputType): InputTransformation { return { transformInput(buffer) { if (!isValid(type, buffer.asCharSequence().toString())) buffer.revertAllChanges(); } }; }
// ```
private fun inputTransformationFor(type: InputType): InputTransformation = object : InputTransformation {
    override fun TextFieldBuffer.transformInput() {
        val proposed = asCharSequence().toString()
        if (!isValidInputText(type, proposed)) {
            revertAllChanges()
        }
    }
}

// What: `SlintTextInput` draws one TextInput state with Compose's BasicTextField or BasicSecureTextField.
// Why: generated screens call it for every Slint TextInput element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintTextInput(state: SlintTextInputState, modifier: Modifier = Modifier, wrapperSemantics = undefined) { ... }
// ```
// What: `@Suppress("DEPRECATION")` keeps Compose's deprecated clipboard manager out of compiler warnings.
// Why: the field still copies, cuts and pastes synchronously; the replacement Clipboard API is suspend.
@Suppress("DEPRECATION")
@Composable
fun SlintTextInput(
    // The field state with its properties, callbacks and text.
    state: SlintTextInputState,
    // The written geometry and semantics of the field node.
    modifier: Modifier = Modifier,
    // The wrapper's authored semantics for a hidden field below it, or null when the field speaks for itself.
    wrapperSemantics: (SemanticsPropertyReceiver.() -> Unit)? = null,
) {
    if (!state.visible) return
    val density = LocalDensity.current
    val viewportChangeCount = LocalSlintFlickableViewportChangeCount.current
    val focusedNow = state.hasFocus
    val bringIntoViewRequester = remember { BringIntoViewRequester() }
    var fieldHeightPx by remember { mutableStateOf(0) }
    val resolvedFontFamily = rememberSlintFontFamily(state.fontFamily, state.fontVariations)
    state.resolvedFontFamily = resolvedFontFamily
    val materialColors = MaterialTheme.colorScheme
    val textColor = state.color ?: materialColors.onSurface
    val selectionBackground = state.selectionBackgroundColor ?: materialColors.primary
    val selectionForeground = state.selectionForegroundColor ?: materialColors.onPrimary
    val textAlign = when (state.horizontalAlignment) {
        HorizontalAlignment.Start -> TextAlign.Start
        HorizontalAlignment.End -> TextAlign.End
        HorizontalAlignment.Left -> TextAlign.Left
        HorizontalAlignment.Center -> TextAlign.Center
        HorizontalAlignment.Right -> TextAlign.Right
    }
    // What: `metrics` is the measurer of this field's font at this density.
    // Why: the drawn style must be the style the layout measured with, so wrapped lines fit the box the layout gave.
    val metrics = rememberSlintTextMetrics(resolvedFontFamily)
    // What: `textStyle` is the measured style for this field, recoloured and aligned for drawing.
    // Why: its line height is Slint's factor times the font's natural height, as the measurer counted.
    val textStyle = metrics.textStyle(
        fontSize = state.fontSize,
        fontWeight = state.fontWeight,
        letterSpacing = state.letterSpacing,
        fontItalic = state.fontItalic,
        fontFamily = resolvedFontFamily,
        lineHeightFactor = state.lineHeightFactor,
    ).copy(
        color = textColor,
        textAlign = textAlign,
    )
    val keyboardType = when (state.inputType) {
        InputType.Number -> KeyboardType.Number
        InputType.Decimal -> KeyboardType.Decimal
        InputType.Password -> KeyboardType.Password
        InputType.Text, InputType.Search -> KeyboardType.Text
    }
    val imeAction = when {
        !state.singleLine -> ImeAction.Default
        state.inputType == InputType.Search -> ImeAction.Search
        else -> ImeAction.Done
    }
    val keyboardOptions = if (state.plainKeyboard) {
        KeyboardOptions(
            keyboardType = KeyboardType.Ascii,
            imeAction = imeAction,
            capitalization = KeyboardCapitalization.None,
            autoCorrectEnabled = false,
        )
    } else {
        KeyboardOptions(keyboardType = keyboardType, imeAction = imeAction)
    }
    val inputType = state.inputType
    val inputTransformation = remember(inputType) { inputTransformationFor(inputType) }
    val fieldState = state.fieldState
    val outputTransformation = remember(fieldState, selectionForeground) {
        object : OutputTransformation {
            override fun TextFieldBuffer.transformOutput() {
                val selection = state.fieldState.selection
                if (selection.min < selection.max) {
                    val start = selection.min.coerceIn(0, length)
                    val end = selection.max.coerceIn(start, length)
                    if (start < end) {
                        addStyle(SpanStyle(color = selectionForeground), start, end)
                    }
                }
            }
        }
    }
    val focusRequester = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    val clipboardManager = LocalClipboardManager.current
    val focusHost = LocalSlintFocusHost.current
    val focusOrder = LocalSlintFocusOrder.current
    val focusScope = remember { SlintFocusScopeState() }
    DisposableEffect(focusHost, focusScope, focusOrder) {
        if (focusHost != null) {
            focusScope.host = focusHost
            focusScope.orderPath = focusOrder
            focusScope.focusOnClick = false
            focusScope.focusRequest = { state.focus() }
            focusHost.register(focusScope)
        }
        onDispose {
            if (focusScope.hasFocus) {
                focusScope.composeFocusChanged(false)
            }
            if (focusHost != null) focusHost.unregister(focusScope)
        }
    }
    val roleNone = state.accessibleRole == AccessibleRole.None
    val label = state.accessibleLabel
    val description = state.accessibleDescription
    val value = state.accessibleValue

    DisposableEffect(state, focusRequester, focusManager, clipboardManager) {
        state.attach(focusRequester, focusManager, clipboardManager)
        onDispose {
            state.detach()
        }
    }
    SideEffect {
        if (focusHost != null && focusScope.enabled != state.enabled) {
            focusScope.enabled = state.enabled
        }
    }
    LaunchedEffect(state) {
        snapshotFlow {
            val field = state.fieldState
            FieldSnapshot(field.text.toString(), field.selection, field.composition)
        }.collect { snapshot ->
            state.handleFieldSnapshot(snapshot)
        }
    }
    val focusToken = state.focusRequestToken
    LaunchedEffect(focusToken) {
        if (focusToken != 0) {
            try {
                focusRequester.requestFocus()
            } catch (_: IllegalStateException) {
                // Not attached yet; the next composition retries with the same token.
            }
        }
    }
    LaunchedEffect(viewportChangeCount, focusedNow) {
        if (!focusedNow) return@LaunchedEffect
        val layout = state.textLayoutResult?.invoke() ?: return@LaunchedEffect
        val caret = fieldState.selection.max.coerceIn(0, layout.layoutInput.text.length)
        val cursor = layout.getCursorRect(caret)
        val textOffset = when (state.verticalAlignment) {
            VerticalAlignment.Top -> 0f
            VerticalAlignment.Center -> max(0f, (fieldHeightPx - layout.size.height) / 2f)
            VerticalAlignment.Bottom -> max(0f, (fieldHeightPx - layout.size.height).toFloat())
        }
        bringIntoViewRequester.bringIntoView(
            Rect(cursor.left, cursor.top + textOffset, cursor.right, cursor.bottom + textOffset),
        )
    }

    val semanticsModifier = if (wrapperSemantics != null) {
        Modifier.semantics(mergeDescendants = true) {
            wrapperSemantics()
        }
    } else if (roleNone) {
        Modifier.clearAndSetSemantics { }
    } else {
        // What:     `remember(text, label, value, description) { { ... } }` keeps one block for the field's words and makes
        //           a new one when one of the four changes.
        // Why:      Compose asks the field for its words again only when it is given another block. A text that the app
        //           writes while another control has the keyboard was drawn and still read out as the old one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = useMemo(() => () => ({ label, value: value ?? description }), [text, label, value, description]);
        // ```
        val words: SemanticsPropertyReceiver.() -> Unit = remember(state.text, label, value, description) {
            {
                if (label != null) {
                    contentDescription = label
                }
                val spokenValue = value ?: description
                if (spokenValue != null) {
                    stateDescription = spokenValue
                }
            }
        }
        Modifier.semantics(mergeDescendants = true, properties = words)
    }
    val fieldModifier = modifier
        .focusRequester(focusRequester)
        .onSizeChanged { fieldHeightPx = it.height }
        .bringIntoViewRequester(bringIntoViewRequester)
        .onFocusChanged { focusState ->
            state.updateFocus(focusState.isFocused)
            if (focusHost != null) focusScope.composeFocusChanged(focusState.isFocused)
        }
        .onPreviewKeyEvent { event ->
            if (!state.enabled) return@onPreviewKeyEvent false
            val native = event.nativeKeyEvent
            val slintEvent = toSlintKeyEvent(event)
            when (native.action) {
                AndroidKeyEvent.ACTION_DOWN -> {
                    val handler = state.keyPressed
                    if (handler != null && handler(slintEvent) == EventResult.Accept) {
                        return@onPreviewKeyEvent true
                    }
                    if (!state.readOnly && state.singleLine &&
                        (native.keyCode == AndroidKeyEvent.KEYCODE_ENTER ||
                            native.keyCode == AndroidKeyEvent.KEYCODE_NUMPAD_ENTER)
                    ) {
                        state.accepted?.invoke()
                        return@onPreviewKeyEvent true
                    }
                }
                AndroidKeyEvent.ACTION_UP -> {
                    val handler = state.keyReleased
                    if (handler != null && handler(slintEvent) == EventResult.Accept) {
                        return@onPreviewKeyEvent true
                    }
                }
                else -> Unit
            }
            false
        }
        .then(semanticsModifier)
    val keyboardActionHandler = KeyboardActionHandler { performDefault ->
        if (state.singleLine) {
            state.accepted?.invoke()
        } else {
            performDefault()
        }
    }
    val contentAlignment = when (state.verticalAlignment) {
        VerticalAlignment.Top -> Alignment.TopStart
        VerticalAlignment.Center -> Alignment.CenterStart
        VerticalAlignment.Bottom -> Alignment.BottomStart
    }
    val decorator = object : TextFieldDecorator {
        @Composable
        override fun Decoration(innerTextField: @Composable () -> Unit) {
            Box(
                modifier = Modifier.fillMaxSize(),
                contentAlignment = contentAlignment,
            ) {
                Box(
                    modifier = Modifier.fillMaxWidth(),
                    propagateMinConstraints = true,
                ) {
                    innerTextField()
                }
            }
        }
    }
    CompositionLocalProvider(
        LocalTextSelectionColors provides TextSelectionColors(
            handleColor = textColor,
            backgroundColor = selectionBackground,
        ),
    ) {
        key(density.fontScale) {
        if (state.inputType == InputType.Password) {
            BasicSecureTextField(
                state = fieldState,
                modifier = fieldModifier,
                enabled = state.enabled,
                readOnly = state.readOnly,
                inputTransformation = inputTransformation,
                textStyle = textStyle,
                keyboardOptions = keyboardOptions,
                onKeyboardAction = keyboardActionHandler,
                onTextLayout = { layoutResult -> state.textLayoutResult = layoutResult },
                cursorBrush = SolidColor(textColor),
                decorator = decorator,
                textObfuscationMode = TextObfuscationMode.Hidden,
                textObfuscationCharacter = '*',
            )
        } else {
            BasicTextField(
                state = fieldState,
                modifier = fieldModifier,
                enabled = state.enabled,
                readOnly = state.readOnly,
                inputTransformation = inputTransformation,
                textStyle = textStyle,
                keyboardOptions = keyboardOptions,
                onKeyboardAction = keyboardActionHandler,
                lineLimits = if (state.singleLine) {
                    TextFieldLineLimits.SingleLine
                } else {
                    TextFieldLineLimits.MultiLine()
                },
                onTextLayout = { layoutResult -> state.textLayoutResult = layoutResult },
                cursorBrush = SolidColor(textColor),
                outputTransformation = outputTransformation,
                decorator = decorator,
            )
        }
        }
    }
}
