package screensonce.runtime

// What: `import androidx.compose.foundation.background` fills a box with a brush.
// Why: rectangles and window roots draw their background with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background

// What: `import androidx.compose.foundation.border` draws an outline around a box.
// Why: a rectangle's `border-width` and `border-color` draw through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { border } from '@compose/foundation';
// ```
import androidx.compose.foundation.border

// What: `import androidx.compose.ui.draw.alpha` applies an opacity to content.
// Why: an element's `opacity` property dims it and its children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { alpha } from '@compose/ui';
// ```
import androidx.compose.ui.draw.alpha

// What: `import androidx.compose.ui.semantics.semantics` attaches accessibility semantics to a box.
// Why: what a screen reader hears is set from the `.slint` accessibility properties through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { semantics } from '@compose/ui';
// ```
import androidx.compose.ui.semantics.semantics

// What: `import androidx.compose.ui.semantics.contentDescription, role, stateDescription, onClick` are
// the semantic properties a screen reader reads.
// Why: role, name, state and action of each element come out of semicolons set here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { contentDescription, role, stateDescription, onClick } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.Role

// What: `import androidx.compose.ui.graphics.Color` is Compose's ARGB color.
// Why: views and helpers read and build colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.Brush` is a fill: solid or gradient.
// Why: backgrounds and the `color()` cast helper use it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.linearGradient` builds a linear gradient brush.
// Why: a Slint `linear-gradient(...)` background becomes a Compose gradient brush.
//
// In TS you'd write (pseudocode):
// ```ts
// import { linearGradient } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.linearGradient

// What: `import androidx.compose.material3.Text` and `MaterialTheme` draw text with Material 3 defaults.
// Why: a text with no color named in the `.slint` file takes Material 3's on-surface color.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text

// What: `import androidx.compose.ui.text.font.FontWeight` types the font weight of drawn text.
// Why: Slint's `font-weight` number becomes a Compose font weight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontWeight

// What: `import androidx.compose.ui.text.style.TextAlign` aligns drawn text horizontally.
// Why: Slint's `horizontal-alignment` maps onto Compose's text alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextAlign

// What: `import androidx.compose.ui.text.style.TextOverflow` cuts text too long for its box.
// Why: Slint's `overflow` property maps onto it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.material3.Text as MaterialText

// What: `import androidx.compose.ui.unit.sp` converts a scaled-pixel number to Compose text size.
// Why: font sizes follow the system's text size in scaled pixels (sp).
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.sp

// What: `fun Brush.color(): Color` returns the single color of a solid brush.
// Why: Slint lets a `brush` be cast to its `color`.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorOf(brush: Brush): Color { return brush.value; }
// ```
fun Brush.color(): Color = this.value

// What: `fun linearGradient(angleDegrees: Float, vararg stops: Pair<Float, Color>): Brush` builds a
// linear gradient at the given angle.
// Why: Slint's `linear-gradient(angle, ...)` becomes this helper call.
//
// In TS you'd write (pseudocode):
// ```ts
// function linearGradient(angle: number, stops: [number, Color][]): Brush { ... }
// ```
fun linearGradient(angleDegrees: Float, vararg stops: Pair<Float, Color>): Brush {
    // Radians of the angle; Slint measures from the bottom edge upward.
    val radians = angleDegrees * kotlin.math.PI.toFloat() / 180f
    // Direction vector's horizontal part.
    val dx = kotlin.math.sin(radians)
    // Direction vector's vertical part.
    val dy = -kotlin.math.cos(radians)
    // Start and end points are the unit square's corners along that direction.
    val startX = 0.5f - dx * 0.5f
    val startY = 0.5f - dy * 0.5f
    val endX = 0.5f + dx * 0.5f
    val endY = 0.5f + dy * 0.5f
    // Kotlin's `linearGradient` takes positions and colors; the pair list has nulls for 1.7+.
    return Brush.linearGradient(
        colorStops = stops.map { it.first to it.second }.toTypedArray(),
        start = androidx.compose.ui.geometry.Offset(startX, startY),
        end = androidx.compose.ui.geometry.Offset(endX, endY),
    )
}

// What: `fun accessibleRoleOf(role: AccessibleRole?): Role?` maps a Slint accessible role to Compose's.
// Why: Compose semantics takes a `Role` enum, whose values are a subset of Slint's.
//
// In TS you'd write (pseudocode):
// ```ts
// function accessibleRoleOf(role?: AccessibleRole): Role | undefined
// ```
fun accessibleRoleOf(role: AccessibleRole?): Role? = when (role) {
    // A button.
    AccessibleRole.Button -> Role.Button
    // A checkbox.
    AccessibleRole.Checkbox -> Role.Checkbox
    // A switch.
    AccessibleRole.Switch -> Role.Switch
    // A radio button.
    AccessibleRole.RadioButton -> Role.RadioButton
    // A tab.
    AccessibleRole.Tab -> Role.Tab
    // A list item.
    AccessibleRole.ListItem -> Role.Button
    // A picture.
    AccessibleRole.Image -> Role.Image
    // Any other role maps to no Compose role; the label still reads.
    else -> null
}

// What: `fun Modifier.slintSemantics(item: SlintItem): Modifier` attaches what a screen reader hears.
// Why: role, name, description, value, state and the default action come from the `.slint` file's
// accessibility properties.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSemantics(item: SlintItem): Modifier {
//   return semantics {
//     item.accessibleRole.value?.let { role = accessibleRoleOf(it) };
//     item.accessibleLabel.value?.let { contentDescription = it };
//     ...; item.accessibleChecked.value?.let { stateDescription = it ? "checked" : "not checked" };
//     item.actionDefault?.let { onClick(label = item.accessibleLabel.value ?: "activate") { it(); true } };
//   };
// }
// ```
fun Modifier.slintSemantics(item: SlintItem): Modifier = this.semantics {
    // Role announced for the element.
    item.accessibleRole.value?.let { role = accessibleRoleOf(it) }
    // Name read aloud: label, description or value.
    val label = item.accessibleLabel.value
    val description = item.accessibleDescription.value
    val value = item.accessibleValue.value
    if (label != null) contentDescription = label
    if (description != null) contentDescription = description
    if (value != null) stateDescription = value
    // Checked state for checkable elements.
    item.accessibleChecked.value?.let { stateDescription = if (it) "checked" else "not checked" }
    // The default action, when the file or a touch area provides one.
    val action = item.actionDefault
    if (action != null) {
        onClick(label = label ?: "activate") {
            action()
            true
        }
    }
}

// What: `@Composable fun WindowView(item: WindowItem, state: SlintComponent, content)` draws the
// window root's background and children.
// Why: the window root fills the screen and paints its background behind all children.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function WindowView(item, state, content) {
//   Box(Modifier.fillMaxSize().background(item.background.value).slintSemantics(item)) { content() }
// }
// ```
@Composable
fun WindowView(item: WindowItem, state: SlintComponent, content: @Composable () -> Unit) {
    Box(
        Modifier
            .slintPlace(item.x, item.y, item.width, item.height)
            .background(item.background.value)
            .alpha(item.opacity.value)
            .slintSemantics(item),
    ) { content() }
}

// What: `@Composable fun RectView(item: RectItem, state: SlintComponent, content)` draws a rectangle's
// fill, border and rounded corners around its children.
// Why: every rectangle in the tree draws through this one view.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function RectView(item, state, content) {
//   Box(Modifier.background(item.background.value).border(...).clip(...).slintSemantics(item)) { content() }
// }
// ```
@Composable
fun RectView(item: RectItem, state: SlintComponent, content: @Composable () -> Unit) {
    // Corner shape from the four radii when any is set, else the common radius.
    val shape = if (
        item.borderTopLeftRadius.value != 0f || item.borderTopRightRadius.value != 0f ||
        item.borderBottomLeftRadius.value != 0f || item.borderBottomRightRadius.value != 0f
    ) {
        RoundedCornerShape(
            topStart = item.borderTopLeftRadius.value.dp,
            topEnd = item.borderTopRightRadius.value.dp,
            bottomEnd = item.borderBottomRightRadius.value.dp,
            bottomStart = item.borderBottomLeftRadius.value.dp,
        )
    } else {
        RoundedCornerShape(item.borderRadius.value.dp)
    }
    // Draw the fill, border and clip; children sit inside.
    Box(
        Modifier
            .background(item.background.value, shape)
            .then(
                if (item.borderWidth.value > 0f) {
                    Modifier.border(item.borderWidth.value.dp, item.borderColor.value, shape)
                } else {
                    Modifier
                },
            )
            .then(if (item.clip.value) Modifier.clip(shape) else Modifier)
            .alpha(item.opacity.value)
            .slintSemantics(item),
    ) { content() }
}

// What: `@Composable fun TextView(item: TextItem, state: SlintComponent)` draws a text with its font,
// color, alignment and wrap.
// Why: a text's properties come from the `.slint` file; its color defaults to Material 3's.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TextView(item, state) {
//   MaterialText(text = item.text.value, color = item.color.value?.color() ?: MaterialTheme.colorScheme.onSurface, ...)
// }
// ```
@Composable
fun TextView(item: TextItem, state: SlintComponent) {
    // Text alignment from Slint's horizontal alignment.
    val alignment = when (item.horizontalAlignment.value) {
        HorizontalAlignment.Left -> TextAlign.Left
        HorizontalAlignment.Center -> TextAlign.Center
        HorizontalAlignment.Right -> TextAlign.Right
    }
    // Draw the text; `softWrap` follows Slint's wrap, whose default is no-wrap.
    MaterialText(
        text = item.text.value,
        modifier = Modifier.slintSemantics(item),
        color = item.color.value?.color() ?: MaterialTheme.colorScheme.onSurface,
        fontSize = (item.fontSize.value * state.ctx.scaleFactor).sp,
        fontWeight = FontWeight(item.fontWeight.value),
        textAlign = alignment,
        softWrap = item.wrap.value == TextWrap.WordWrap,
        overflow = if (item.overflow.value == TextOverflow.Elide) {
            androidx.compose.ui.text.style.TextOverflow.Ellipsis
        } else {
            androidx.compose.ui.text.style.TextOverflow.Clip
        },
    )
}

// What: `@Composable fun ImageView(item: ImageItem, state: SlintComponent)` draws a picture.
// Why: a picture's source and fit come from the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function ImageView(item, state) {
//   val bitmap = state.ctx.host.image(item.source.value.name);
//   if (bitmap == null) Box(Modifier) else Image(bitmap = bitmap, contentScale = ...);
// }
// ```
@Composable
fun ImageView(item: ImageItem, state: SlintComponent) {
    // Bitmap from the host, when it can load this picture name.
    val bitmap = state.ctx.host.image(item.source.value.name)
    if (bitmap != null) {
        androidx.compose.foundation.Image(
            bitmap = bitmap,
            contentDescription = item.accessibleLabel.value,
            modifier = Modifier.slintSemantics(item),
        )
    } else {
        // No loader or no picture: an empty box of the picture's size keeps the layout intact.
        Box(Modifier)
    }
}

// What: `@Composable fun TouchView(item: TouchItem, state: SlintComponent)` answers taps and presses.
// Why: a touch area draws nothing; taps call its callbacks, and presses update `pressed` and call
// `pressed`'s callback.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TouchView(item, state) {
//   Box(Modifier.fillMaxSize().pointerInput(item.enabled) { detectTapGestures(onPress = ..., onTap = ...) });
// }
// ```
@Composable
fun TouchView(item: TouchItem, state: SlintComponent) {
    Box(
        Modifier
            .slintPlace(item.x, item.y, item.width, item.height)
            .pointerInput(item.enabled) {
                detectTapGestures(
                    onPress = {
                        // Only an enabled area answers presses.
                        if (!item.enabled.value) return@detectTapGestures
                        item.pressed.set(true)
                        item.cbPressed.f?.invoke()
                        // Wait for the finger to lift or leave.
                        tryAwaitRelease()
                        item.pressed.set(false)
                        item.cbReleased.f?.invoke()
                    },
                    onTap = {
                        // A tap fires the clicked callback when enabled.
                        if (item.enabled.value) item.cbClicked.f?.invoke()
                    },
                )
            }
            .slintSemantics(item),
    )
}

// What: `@Composable fun EmptyView(content)` draws nothing and holds children.
// Why: empty placeholders and lowered single-cell layouts keep their children in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function EmptyView(content) { Box { content() } }
// ```
@Composable
fun EmptyView(content: @Composable () -> Unit) {
    Box { content() }
}
