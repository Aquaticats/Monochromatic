package screensonce.runtime

// What: `import androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state.
// Why: `ItemState.assignedWidth` and `assignedHeight` are Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.mutableStateOf` creates Compose state for assigned sizes.
// Why: layout callbacks update them and bindings read them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue` brings the write delegate for Compose state.
// Why: `onSizeChanged` writes the assigned size into state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.Brush` is a fill: a solid colour or a gradient.
// Why: rectangle backgrounds and text colours are brushes in Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` is Compose's 32-bit ARGB colour.
// Why: border colours and default colours are Compose colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` wraps one colour as a brush.
// Why: a rectangle's default background is a transparent solid brush.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `class Img(val name: String)` names a picture the host can load.
// Why: a Slint `image` property holds a picture reference; `Img.NONE` is the absent picture.
//
// In TS you'd write (pseudocode):
// ```ts
// class Img { constructor(public name: string) {} static NONE = new Img(''); }
// ```
class Img(
    // File name of the picture, or empty for none.
    val name: String,
) {
    companion object {
        // The absent picture.
        val NONE = Img("")
    }
}

// What: `open class ItemState` holds the properties every Slint element has: place, size, visibility,
// opacity, accessibility and the assigned Compose size.
// Why: every element state extends it, so the drawing helpers read those properties uniformly.
//
// In TS you'd write (pseudocode):
// ```ts
// class ItemState {
//   x = new Prop(0); y = new Prop(0); width = new Prop(0); height = new Prop(0);
//   visible = new Prop(true); opacity = new Prop(1);
//   accessibleRole = new Prop<AccessibleRole | null>(null);
//   assignedWidth = mutableStateOf(0); assignedHeight = mutableStateOf(0);
//   infoH() { ... } infoV(width) { ... }
// }
// ```
open class ItemState : SlintLayoutInfoSource {
    // Left edge relative to the parent, in logical pixels.
    val x = Prop(0f)
    // Top edge relative to the parent, in logical pixels.
    val y = Prop(0f)
    // Width in logical pixels.
    val width = Prop(0f)
    // Height in logical pixels.
    val height = Prop(0f)
    // What: `val layoutOrder` is the written `layout-order` of this element in a box layout.
    // Why: a box layout sorts cells by it while screen-reader order stays declaration order.
    val layoutOrder = Prop(0)
    // What: `val slintTestId` is the written element id used as a test tag.
    // Why: the conformance bench and UI tests find the drawn element by its written `.slint` name.
    val slintTestId = Prop("")
    // Whether the element is drawn, answers touches and is read aloud.
    val visible = Prop(true)
    // Opacity from 0 to 1.
    val opacity = Prop(1f)
    // What a screen reader announces the element as, or null for the element's natural role.
    val accessibleRole = Prop<AccessibleRole?>(null)
    // The name a screen reader reads.
    val accessibleLabel = Prop<String?>(null)
    // A longer description.
    val accessibleDescription = Prop<String?>(null)
    // The current value read aloud.
    val accessibleValue = Prop<String?>(null)
    // Smallest value the read-aloud value may take.
    val accessibleValueMinimum = Prop<Float?>(null)
    // Largest value the read-aloud value may take.
    val accessibleValueMaximum = Prop<Float?>(null)
    // Step one increment or decrement moves the value by.
    val accessibleValueStep = Prop<Float?>(null)
    // Whether a checkable element is checked.
    val accessibleChecked = Prop<Boolean?>(null)
    // Whether the element can be checked; null when the source did not say.
    val accessibleCheckable = Prop<Boolean?>(null)
    // Whether the element accepts input; every element starts enabled.
    val accessibleEnabled = Prop(true)
    // Whether an expandable element is open; null when the source did not say.
    val accessibleExpanded = Prop<Boolean?>(null)
    // Whether the element has an expand action; null when the source did not say.
    val accessibleExpandable = Prop<Boolean?>(null)
    // Place of the element in its list, from zero; null when the source did not say.
    val accessibleItemIndex = Prop<Int?>(null)
    // Number of items in the list the element belongs to; null when the source did not say.
    val accessibleItemCount = Prop<Int?>(null)
    // Whether a selectable item is selected; null when the source did not say.
    val accessibleItemSelected = Prop<Boolean?>(null)
    // Whether an item can be selected; null when the source did not say.
    val accessibleItemSelectable = Prop<Boolean?>(null)
    // Item index inside the list that should receive delegated focus.
    val accessibleDelegateFocus = Prop<Int?>(null)
    // How urgently a change of this element is announced; null when not a live region.
    val accessibleLiveRegion = Prop<AccessibleLiveness?>(null)
    // Whether a text input is read-only; null when the source did not say.
    val accessibleReadOnly = Prop<Boolean?>(null)
    // Placeholder text of a text input.
    val accessiblePlaceholderText = Prop<String?>(null)
    // What the screen reader's default action runs.
    val actionDefault = Cb<() -> Unit>()
    // What raising the value does.
    val actionIncrement = Cb<() -> Unit>()
    // What lowering the value does.
    val actionDecrement = Cb<() -> Unit>()
    // What setting a value does.
    val actionSetValue = Cb<(String) -> Unit>()
    // What opening an expandable element does.
    val actionExpand = Cb<() -> Unit>()
    // Width Compose actually assigned to this element, in logical pixels.
    var assignedWidth: Float by mutableStateOf(0f)
    // Height Compose actually assigned to this element, in logical pixels.
    var assignedHeight: Float by mutableStateOf(0f)

    // What: `override fun infoH(ownHeight: Float = Float.NaN): LayoutInfo` reports horizontal constraints.
    // Why: a parent layout solves widths by asking this pure function, never by measuring Compose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoH(ownHeight = NaN): LayoutInfo { return { min: this.width.value, preferred: this.width.value, ... }; }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo {
        // A written fixed width sets all three absolute bounds.
        val fixed = width.value
        if (fixed > 0f) return LayoutInfo(min = fixed, preferred = fixed, max = fixed)
        // A plain item without a fixed size prefers zero.
        return LayoutInfo()
    }

    // What: `override fun infoV(assignedWidth: Float): LayoutInfo` reports vertical constraints at a width.
    // Why: a parent layout solves heights after widths, through this pure function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(assignedWidth: number): LayoutInfo { return { min: this.height.value, preferred: this.height.value }; }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo {
        // A written fixed height sets all three absolute bounds.
        val fixed = height.value
        if (fixed > 0f) return LayoutInfo(min = fixed, preferred = fixed, max = fixed)
        // A plain item without a fixed size prefers zero.
        return LayoutInfo()
    }
}

// What: `open class SlintRootState : RectangleState()` is the base of a component whose root is a Window,
// Rectangle or another plain item.
// Why: every drawn root carries a background, clip and window settings; components inherit from it.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintRootState extends RectangleState { clip = ...; title = ...; }
// ```
open class SlintRootState : RectangleState() {
    // The window's title.
    val title = Prop("")
    // Preferred width the app may use for the window.
    val preferredWidth = Prop(0f)
    // Preferred height the app may use for the window.
    val preferredHeight = Prop(0f)
    // The window's default text size.
    val defaultFontSize = Prop(14f)
}

// What: `open class RectangleState : ItemState()` is a rectangle with fill, border and corner radii.
// Why: rectangles draw fills and outlines and hold children.
//
// In TS you'd write (pseudocode):
// ```ts
// class RectangleState extends ItemState { background = new Prop(NO_BRUSH); borderRadius = ...; }
// ```
open class RectangleState : ItemState() {
    // Fill brush of the rectangle.
    val background = Prop<Brush>(SolidColor(Color.Transparent))
    // Border colour.
    val borderColor = Prop<Color>(Color.Transparent)
    // Border width in logical pixels.
    val borderWidth = Prop(0f)
    // Corner radius of all four corners.
    val borderRadius = Prop(0f)
    // Top-left corner radius.
    val borderTopLeftRadius = Prop(0f)
    // Top-right corner radius.
    val borderTopRightRadius = Prop(0f)
    // Bottom-left corner radius.
    val borderBottomLeftRadius = Prop(0f)
    // Bottom-right corner radius.
    val borderBottomRightRadius = Prop(0f)
    // Whether children are clipped to the rounded outline.
    val clip = Prop(false)
    // Blur radius of the drop shadow in logical pixels; zero draws no blur.
    val dropShadowBlur = Prop(0f)
    // Horizontal offset of the drop shadow in logical pixels.
    val dropShadowOffsetX = Prop(0f)
    // Vertical offset of the drop shadow in logical pixels.
    val dropShadowOffsetY = Prop(0f)
    // Colour and alpha of the drop shadow.
    val dropShadowColor = Prop(Color.Transparent)
}

// What: `class TextState : ItemState()` is a text element with its characters and font.
// Why: texts draw their characters and measure their preferred size from the text and font.
//
// In TS you'd write (pseudocode):
// ```ts
// class TextState extends ItemState { text = new Prop(''); fontSize = new Prop(14); ... }
// ```
open class TextState : ItemState() {
    // What: `var metrics: SlintTextMetrics?` is the measurer the drawn text uses, installed by the composable.
    // Why: text layout info must measure the same font and density Compose draws with.
    var metrics: SlintTextMetrics? = null
    // The characters drawn.
    val text = Prop("")
    // Text colour as a brush, or null for Material 3's default on-surface colour.
    val color = Prop<Brush?>(null)
    // Font size in logical pixels.
    val fontSize = Prop(14f)
    // Font weight (400 regular, 700 bold).
    val fontWeight = Prop(400)
    // Whether the text is italic.
    val fontItalic = Prop(false)
    // Extra spacing between letters in logical pixels.
    val letterSpacing = Prop(0f)
    // Horizontal alignment inside the text's box.
    val horizontalAlignment = Prop(HorizontalAlignment.Left)
    // Vertical alignment inside the text's box.
    val verticalAlignment = Prop(VerticalAlignment.Top)
    // Whether the text wraps at word boundaries.
    val wrap = Prop(TextWrap.NoWrap)
    // How text too long for its box is cut.
    val overflow = Prop(TextOverflow.Clip)
    // Line height multiplier.
    val lineHeightFactor = Prop(1f)
    // Most lines to show; zero or less shows every line.
    val maxLines = Prop(0)

    // What: `override fun infoH(ownHeight)` measures the text's horizontal preferred width with Compose's measurer.
    // Why: a parent layout solves the label's width without asking Compose to measure the Text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoH(ownHeight = NaN): LayoutInfo { return textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo {
        // Fall back to an approximate width when no composable has installed metrics yet.
        val installed = metrics ?: return LayoutInfo(
            min = text.value.length * fontSize.value * 0.6f,
            preferred = text.value.length * fontSize.value * 0.6f,
        )
        return textInfoH(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
        )
    }

    // What: `override fun infoV(assignedWidth)` measures the text's height at the width its parent assigned.
    // Why: wrapped text's height changes with width, so a layout asks before measuring the cell once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(assignedWidth: number): LayoutInfo { return textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo {
        // Fall back to one line when no composable has installed metrics yet.
        val installed = metrics ?: return LayoutInfo(
            min = fontSize.value * lineHeightFactor.value,
            preferred = fontSize.value * lineHeightFactor.value,
        )
        return textInfoV(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            assignedWidth = assignedWidth,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
        )
    }
}

// What: `class TouchAreaState : ItemState()` is a touch area: it draws nothing and answers presses.
// Why: touch areas report clicks, presses and hover through callbacks and state.
//
// In TS you'd write (pseudocode):
// ```ts
// class TouchAreaState extends ItemState { enabled = new Prop(true); pressed = new Prop(false); clicked = new Cb(); }
// ```
open class TouchAreaState : ItemState() {
    // Whether the area accepts touches.
    val enabled = Prop(true)
    // Whether the area is currently held down.
    val pressed = Prop(false)
    // Whether a pointer is hovering over the area.
    val hasHover = Prop(false)
    // The pointer cursor shown over the area.
    val mouseCursor = Prop(MouseCursor.Default)
    // Fires on a tap.
    val clicked = Cb<() -> Unit>()
    // Fires when a press starts.
    val pressedCallback = Cb<() -> Unit>()
    // Fires when a press ends.
    val releasedCallback = Cb<() -> Unit>()
}

// What: `class ImageState : ItemState()` is a picture element.
// Why: pictures draw their image with a fit mode.
//
// In TS you'd write (pseudocode):
// ```ts
// class ImageState extends ItemState { source = new Prop(Img.NONE); imageFit = new Prop(ImageFit.Contain); }
// ```
open class ImageState : ItemState() {
    // The picture to draw.
    val source = Prop<Img>(Img.NONE)
    // How the picture fills its box.
    val imageFit = Prop(ImageFit.Contain)
}

// What: `class EmptyState : ItemState()` is an empty element with no drawing of its own.
// Why: plain placeholders keep their children in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// class EmptyState extends ItemState {}
// ```
open class EmptyState : ItemState()
