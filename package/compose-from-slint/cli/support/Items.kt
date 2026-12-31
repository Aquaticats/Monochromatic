package screensonce.runtime

// What: `import androidx.compose.foundation.layout.Box` is Compose's plain layout container.
// Why: every Slint item is a box placed in its parent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box

// What: `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why: the support views are composables called from the generated tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.ui.Modifier` is Compose's per-element configuration chain.
// Why: placement, drawing and semantics attach to one Box or Text through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.layout.layout` lets a modifier measure and place its content.
// Why: Slint's x/y/width/height are absolute logical pixels; the placement modifier measures the child
// at the size the geometry expressions give and places it at the offset they give.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout

// What: `import androidx.compose.ui.unit.Constraints` describes the limits a parent gives a child.
// Why: the placement modifier measures its content at fixed width and height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints

// What: `import androidx.compose.ui.unit.dp` converts a logical pixel number to Compose density pixels.
// Why: geometry expressions yield Slint logical pixels, which Compose measures in dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `import androidx.compose.ui.graphics.Color` is Compose's ARGB color.
// Why: item properties hold colors the views read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.Brush` is a fill: solid color or gradient.
// Why: a rectangle or window background is a brush in Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.material3.Text and MaterialTheme` are Material 3's text view and theme.
// Why: text draws with Material 3's default color when the `.slint` file names none.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text

// What: `import androidx.compose.foundation.gestures.detectTapGestures` recognizes tap, press and hold.
// Why: a TouchArea answers taps and presses through Compose's pointer input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { detectTapGestures } from '@compose/foundation';
// ```
import androidx.compose.foundation.gestures.detectTapGestures

// What: `import androidx.compose.ui.input.pointer.pointerInput` attaches a pointer-input handler.
// Why: a touch area listens for taps and presses on its box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pointerInput } from '@compose/ui';
// ```
import androidx.compose.ui.input.pointer.pointerInput

// What: `import androidx.compose.foundation.layout.fillMaxSize` sizes a box to its parent's inner size.
// Why: the window root fills the screen and views fill their placed cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What: `import androidx.compose.ui.draw.clip` clips drawing to a rounded shape.
// Why: a rectangle with `clip: true` cuts its children at its rounded corners.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clip } from '@compose/ui';
// ```
import androidx.compose.ui.draw.clip

// What: `import androidx.compose.foundation.shape.RoundedCornerShape` builds a rounded rectangle shape.
// Why: Slint's border-radius and its four corner radii map onto rounded shapes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundedCornerShape } from '@compose/foundation';
// ```
import androidx.compose.foundation.shape.RoundedCornerShape

// What: `interface SlintComponent` is the base every generated component state class implements.
// Why: views take the state to reach the context and its geometry readers.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SlintComponent { readonly ctx: SlintContext; }
// ```
interface SlintComponent {
    // The platform answers and context shared by the whole window.
    val ctx: SlintContext
}

// What: `class Img(val name: String)` names a picture the generator copied beside the output.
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

// What: `open class SlintItem` holds the properties every element has: place, size, visibility, opacity
// and what a screen reader hears.
// Why: every item class extends it, so the support views read those properties uniformly.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintItem { x = new Prop(0); y = ...; accessibleRole = new Prop<AccessibleRole | undefined>(undefined); }
// ```
open class SlintItem {
    // Left edge relative to the parent, in logical pixels.
    val x = Prop(0f)
    // Top edge relative to the parent, in logical pixels.
    val y = Prop(0f)
    // Width in logical pixels.
    val width = Prop(0f)
    // Height in logical pixels.
    val height = Prop(0f)
    // Whether the element is drawn, answers touches and is read aloud.
    val visible = Prop(true)
    // Opacity from 0 to 1.
    val opacity = Prop(1f)
    // What a screen reader announces the element as, or null for none.
    val accessibleRole = Prop<AccessibleRole?>(null)
    // The name a screen reader reads.
    val accessibleLabel = Prop<String?>(null)
    // A longer description.
    val accessibleDescription = Prop<String?>(null)
    // The current value read aloud.
    val accessibleValue = Prop<String?>(null)
    // Whether a checkable element is checked.
    val accessibleChecked = Prop<Boolean?>(null)
    // What the screen reader's default action runs.
    var actionDefault: (() -> Unit)? = null
    // What raising the value does.
    var actionIncrement: (() -> Unit)? = null
    // What lowering the value does.
    var actionDecrement: (() -> Unit)? = null
    // What setting a value does.
    var actionSetValue: ((String) -> Unit)? = null
}

// What: `class WindowItem : SlintItem()` is the window root element.
// Why: its background and clip draw the window's base fill behind its children.
//
// In TS you'd write (pseudocode):
// ```ts
// class WindowItem extends SlintItem { background = new Prop(NO_BRUSH); clip = new Prop(false); }
// ```
class WindowItem : SlintItem() {
    // The window's background fill.
    val background = Prop<Brush>(NO_BRUSH)
    // Whether children are clipped to the window's bounds.
    val clip = Prop(false)
    // The window's title.
    val title = Prop("")
    // Preferred width the app may use for the window.
    val preferredWidth = Prop(0f)
    // Preferred height the app may use for the window.
    val preferredHeight = Prop(0f)
    // The window's default text size.
    val defaultFontSize = Prop(14f)
}

// What: `class RectItem : SlintItem()` is a rectangle element with fill, border and corners.
// Why: rectangles draw fills and outlines and hold children.
//
// In TS you'd write (pseudocode):
// ```ts
// class RectItem extends SlintItem { background = ...; borderColor = ...; }
// ```
class RectItem : SlintItem() {
    // Fill brush of the rectangle.
    val background = Prop<Brush>(NO_BRUSH)
    // Border color.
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
}

// What: `class TextItem : SlintItem()` is a text element with its characters and font.
// Why: texts draw their characters and are read aloud as their text.
//
// In TS you'd write (pseudocode):
// ```ts
// class TextItem extends SlintItem { text = new Prop(''); color = new Prop<Color | undefined>(undefined); }
// ```
class TextItem : SlintItem() {
    // The characters drawn.
    val text = Prop("")
    // Text color as a brush, or null for Material 3's default on-surface color.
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
}

// What: `class ImageItem : SlintItem()` is a picture element.
// Why: pictures draw their image with a fit mode.
//
// In TS you'd write (pseudocode):
// ```ts
// class ImageItem extends SlintItem { source = new Prop(Img.NONE); imageFit = new Prop(ImageFit.Contain); }
// ```
class ImageItem : SlintItem() {
    // The picture to draw.
    val source = Prop<Img>(Img.NONE)
    // How the picture fills its box.
    val imageFit = Prop(ImageFit.Contain)
}

// What: `class TouchItem : SlintItem()` is a touch area: it draws nothing and answers presses.
// Why: touch areas report taps, presses and releases through callbacks and a pressed property.
//
// In TS you'd write (pseudocode):
// ```ts
// class TouchItem extends SlintItem { enabled = new Prop(true); pressed = new Prop(false); cbClicked = new Cb(); }
// ```
class TouchItem : SlintItem() {
    // Whether the area accepts touches.
    val enabled = Prop(true)
    // Whether the area is currently held down.
    val pressed = Prop(false)
    // Fires on a tap.
    val cbClicked = Cb<() -> Unit>()
    // Fires when a press starts.
    val cbPressed = Cb<() -> Unit>()
    // Fires when a press ends.
    val cbReleased = Cb<() -> Unit>()
}

// What: `class EmptyItem : SlintItem()` is an empty element with no drawing of its own.
// Why: lowered one-child layouts and plain placeholders become empty items in the low-level form.
//
// In TS you'd write (pseudocode):
// ```ts
// class EmptyItem extends SlintItem {}
// ```
class EmptyItem : SlintItem()

// What: `fun Modifier.slintPlace(x, y, width, height)` places and sizes content at Slint's logical
// pixel bounds read inside Compose's layout phase.
// Why: reading the geometry lambdas in `layout` means a changed place or size re-runs only layout, and
// the content is measured at exactly the size Slint's geometry assigns.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintPlace(x, y, width, height): Modifier {
//   return Modifier.layout((measurable, constraints) => {
//     const w = width().dp.roundToPx();
//     const h = height().dp.roundToPx();
//     const placeable = measurable.measure(Constraints.fixed(w, h));
//     return layout(w, h) { placeable.place(x().dp.roundToPx(), y().dp.roundToPx()); };
//   });
// }
// ```
fun Modifier.slintPlace(
    x: () -> Float,
    y: () -> Float,
    width: () -> Float,
    height: () -> Float,
): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        // Size in device pixels; zero falls back to the parent's limit.
        val widthPx = width().let { if (it > 0f) it.dp.roundToPx() else constraints.maxWidth }
        val heightPx = height().let { if (it > 0f) it.dp.roundToPx() else constraints.maxHeight }
        // Measure the content at that fixed size.
        val placeable = measurable.measure(Constraints.fixed(widthPx, heightPx))
        // Place it at the offset Slint gave, measured from the parent's top-left corner.
        layout(widthPx, heightPx) {
            placeable.place(x().dp.roundToPx(), y().dp.roundToPx())
        }
    },
)

// What: `@Composable fun SlintCell(x, y, width, height, content)` places one item's view at its
// compiler-solved bounds.
// Why: every item of the generated tree is a cell in its parent, reading the geometry expressions
// inside the layout phase.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintCell(x, y, width, height, content) { Box(Modifier.slintPlace(x, y, width, height)) { content() } }
// ```
@Composable
fun SlintCell(
    x: () -> Float,
    y: () -> Float,
    width: () -> Float,
    height: () -> Float,
    content: @Composable () -> Unit,
) {
    Box(Modifier.slintPlace(x, y, width, height)) { content() }
}

// What: `fun Modifier.slintVisibility(item: SlintItem)` hides content that Slint's `visible` property
// turns off.
// Why: a hidden element draws nothing, takes no touch and is not read aloud.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintVisibility(item: SlintItem): Modifier
// ```
fun Modifier.slintVisibility(item: SlintItem): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        // When hidden the item takes no room in the layout (a zero-size cell).
        val visible = item.visible.value
        val placeable = measurable.measure(
            if (visible) constraints else Constraints.fixed(0, 0),
        )
        layout(if (visible) placeable.width else 0, if (visible) placeable.height else 0) {
            if (visible) placeable.place(0, 0)
        }
    },
)
