package screensonce.runtime

// What: `import androidx.compose.foundation.background` fills a box with a brush.
// Why: rectangles and roots draw their background with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background

// What: `import androidx.compose.foundation.border` draws an outline around a box.
// Why: a rectangle's border width and colour draw through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { border } from '@compose/foundation';
// ```
import androidx.compose.foundation.border

// What: `import androidx.compose.foundation.gestures.detectTapGestures` recognizes taps and presses.
// Why: a touch area answers taps and presses through Compose's pointer input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { detectTapGestures } from '@compose/foundation';
// ```
import androidx.compose.foundation.gestures.detectTapGestures

// What: `import androidx.compose.foundation.layout.*` brings Box and the size and offset modifiers.
// Why: every element is placed in a Box at Slint's logical pixel bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, height, offset, size, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.requiredHeight
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentSize

// What: `import androidx.compose.foundation.shape.RoundedCornerShape` builds a rounded rectangle shape.
// Why: Slint's border-radius maps onto a rounded shape.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundedCornerShape } from '@compose/foundation';
// ```
import androidx.compose.foundation.shape.RoundedCornerShape

// What: `import androidx.compose.material3.LocalTextStyle` inherits the app's font and line settings.
// Why: generated text must draw in the same font the bench and app supply through the text style.
import androidx.compose.material3.LocalTextStyle

// What: `import androidx.compose.material3.MaterialTheme` provides Material 3's default surface colour.
// Why: a text with no colour named takes Material 3's on-surface colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `import androidx.compose.material3.Text as MaterialText` draws text, renamed to avoid the generated Text call.
// Why: generated Kotlin calls its own `Text(state)` composable and this draws the characters.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text as MaterialText } from '@compose/material3';
// ```
import androidx.compose.material3.Text as MaterialText

// What: `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why: every support view is a composable called from the generated tree.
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
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.draw.alpha` applies opacity to content.
// Why: an element's `opacity` property dims it and its children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { alpha } from '@compose/ui';
// ```
import androidx.compose.ui.draw.alpha

// What: `import androidx.compose.ui.draw.clip` clips drawing to a shape.
// Why: a rectangle with `clip: true` cuts its children at its rounded corners.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clip } from '@compose/ui';
// ```
import androidx.compose.ui.draw.clip

// What: `import androidx.compose.ui.graphics.Brush` is a paint: a solid colour or a gradient.
// Why: rectangle backgrounds and text colours are brushes in Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` is Compose's ARGB colour.
// Why: default colours and text drawing read it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` is a solid brush whose colour can be read.
// Why: text colour is stored as a brush and drawn as its single colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `import androidx.compose.ui.input.pointer.pointerInput` attaches a pointer-input handler.
// Why: a touch area listens for taps on its box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pointerInput } from '@compose/ui';
// ```
import androidx.compose.ui.input.pointer.pointerInput

// What: `import androidx.compose.ui.layout.onSizeChanged` reports the size Compose assigned to a box.
// Why: generated bindings read the size's root was given as assignedWidth and assignedHeight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onSizeChanged } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onSizeChanged

// What: `import androidx.compose.ui.platform.LocalDensity` converts device pixels to logical dp.
// Why: onSizeChanged reports integer device pixels and Slint lengths are logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // Density comes from the composition environment.
// ```
import androidx.compose.ui.platform.LocalDensity

// What: `import androidx.compose.ui.platform.testTag` names a drawn node for UI tests and the conformance bench.
// Why: the bench compares Compose places and sizes by the written `.slint` element id.
import androidx.compose.ui.platform.testTag

// What: `import androidx.compose.ui.semantics.*` brings the accessibility properties a screen reader reads.
// Why: role, name, description, state and the default action come from the `.slint` accessibility properties.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role, clearAndSetSemantics, contentDescription, onClick, role, semantics, stateDescription } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription

// What: `import androidx.compose.ui.text.font.FontWeight` types the weight of drawn text.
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

// What: `import androidx.compose.ui.text.style.TextMotion` turns on Android's linear subpixel advances.
// Why: Slint lays text out with fractional advances, so Compose must draw the same widths.
import androidx.compose.ui.text.style.TextMotion

// What: `import androidx.compose.ui.text.style.TextOverflow` cuts overflow text.
// Why: Slint's `overflow` maps onto clipping or an ellipsis.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextOverflow as ComposeTextOverflow

// What: `import androidx.compose.ui.unit.dp` and `sp` convert logical numbers to Compose units.
// Why: geometry is in dp and font sizes are in sp so system text size applies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What: `fun Modifier.slintTestTag(state)` attaches the element's written id as a test tag when one is present.
// Why: the conformance bench and UI tests find each drawn element by the id written in the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintTestTag(state: ItemState): Modifier { const id = state.slintTestId.value; return id === '' ? this : this.testTag(id); }
// ```
fun Modifier.slintTestTag(state: ItemState): Modifier {
    // The written element id, or empty when the element has none.
    val id = state.slintTestId.value
    // Elements without a written id add no test tag.
    if (id.isEmpty()) return this
    // Attach the id as Compose's test tag.
    return this.testTag(id)
}

// What: `fun accessibleRoleOf(role)` maps a Slint accessible role to Compose's subset.
// Why: Compose's Role enum has fewer values than Slint's; unlisted roles still read their name.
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
    // A picture.
    AccessibleRole.Image -> Role.Image
    // Any other role maps to no Compose role; the label still reads.
    else -> null
}

// What: `fun Modifier.slintSemantics(state, fallbackAction)` attaches what a screen reader hears.
// Why: role, name, description, value, checked state and the default action come from the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSemantics(state: ItemState, fallbackAction?: () => void): Modifier
// ```
fun Modifier.slintSemantics(
    state: ItemState,
    fallbackAction: (() -> Unit)? = null,
): Modifier {
    // An explicit none removes this element and its text from the accessibility tree.
    val roleValue = state.accessibleRole.value
    if (roleValue == AccessibleRole.None) {
        return this.clearAndSetSemantics { }
    }
    // The default action is the authored action, or the touch area's click.
    val action = state.actionDefault.f ?: fallbackAction
    // Without any accessibility data this element adds no semantics node.
    if (
        roleValue == null && state.accessibleLabel.value == null &&
        state.accessibleDescription.value == null && state.accessibleValue.value == null &&
        state.accessibleChecked.value == null && action == null
    ) {
        return this
    }
    // Attach the authored semantics to the element.
    return this.semantics {
        accessibleRoleOf(roleValue)?.let { role = it }
        state.accessibleLabel.value?.let { contentDescription = it }
        state.accessibleDescription.value?.let { contentDescription = it }
        state.accessibleValue.value?.let { stateDescription = it }
        state.accessibleChecked.value?.let { stateDescription = if (it) "checked" else "not checked" }
        if (action != null) {
            onClick(label = state.accessibleLabel.value ?: "Activate") {
                action()
                true
            }
        }
    }
}

// What: `@Composable fun SlintComponent(state, modifier, content)` wraps a component's written children.
// Why: it draws the root's background and border, tracks its assigned size and applies root semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintComponent(state, modifier, content) {
//   Box(modifier.then(sizeOrFill(state)).then(draw(state)).slintSemantics(state)) { content() }
// }
// ```
@Composable
fun SlintComponent(
    state: ItemState,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    // A hidden root draws nothing.
    if (!state.visible.value) {
        return
    }
    // Current density to convert the assigned pixel size to logical dp.
    val density = LocalDensity.current
    // Start from the caller's modifier and give the box the root's own size or fill the parent.
    var base = modifier.then(
        if (state.width.value > 0f && state.height.value > 0f) {
            Modifier.size(state.width.value.dp, state.height.value.dp)
        } else {
            Modifier.fillMaxSize()
        },
    )
    // A rectangle root draws its fill, border and rounded outline.
    if (state is RectangleState) {
        // Shape from the common radius.
        val shape = RoundedCornerShape(state.borderRadius.value.dp)
        // Background fill.
        base = base.background(state.background.value, shape)
        // Border when its width is positive.
        if (state.borderWidth.value > 0f) {
            base = base.border(state.borderWidth.value.dp, state.borderColor.value, shape)
        }
        // Clip children when the source asks for it.
        if (state.clip.value) {
            base = base.clip(shape)
        }
    }
    // Apply opacity and the root's screen-reader semantics.
    base = base.alpha(state.opacity.value).slintSemantics(state)
    // Record the size Compose gave this call so bindings can read it.
    base = base.onSizeChanged { measured ->
        state.assignedWidth = measured.width / density.density
        state.assignedHeight = measured.height / density.density
    }
    // Attach the element's written id as a test tag outside the semantics clear.
    base = base.slintTestTag(state)
    // Draw the root and its written children at Slint's physical top left.
    Box(modifier = base, contentAlignment = AbsoluteAlignment.TopLeft) {
        content()
    }
}

// What: `@Composable fun Rectangle(state, content)` draws a rectangle element around its children.
// Why: every rectangle in the tree draws through this one view.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Rectangle(state: RectangleState, content) {
//   Box(Modifier.fillMaxSize().background(...).border(...).alpha(...).slintSemantics(state)) { content() }
// }
// ```
@Composable
fun Rectangle(
    state: RectangleState,
    content: @Composable () -> Unit = { },
) {
    // A hidden rectangle draws nothing.
    if (!state.visible.value) {
        return
    }
    // Shape from the common radius.
    val shape = RoundedCornerShape(state.borderRadius.value.dp)
    // Compose the rectangle's modifiers.
    var base = Modifier.fillMaxSize().background(state.background.value, shape)
    // Border when its width is positive.
    if (state.borderWidth.value > 0f) {
        base = base.border(state.borderWidth.value.dp, state.borderColor.value, shape)
    }
    // Clip children when the source asks for it.
    if (state.clip.value) {
        base = base.clip(shape)
    }
    // Draw opacity, semantics and children.
    Box(modifier = base.alpha(state.opacity.value).slintSemantics(state).slintTestTag(state), contentAlignment = AbsoluteAlignment.TopLeft) {
        content()
    }
}

// What: `@Composable fun Text(state)` draws a text element with its font, colour, alignment and wrap.
// Why: a text's properties come from the `.slint` file; an explicit `accessible-role: none` speaks nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Text(state: TextState) {
//   MaterialText(text = state.text.value, modifier = ..., fontSize = ..., ...)
// }
// ```
@Composable
fun Text(state: TextState) {
    // A hidden text draws nothing.
    if (!state.visible.value) {
        return
    }
    // Text alignment from Slint's horizontal alignment.
    val alignment = when (state.horizontalAlignment.value) {
        HorizontalAlignment.Left -> TextAlign.Left
        HorizontalAlignment.Start -> TextAlign.Start
        HorizontalAlignment.End -> TextAlign.End
        HorizontalAlignment.Center -> TextAlign.Center
        HorizontalAlignment.Right -> TextAlign.Right
    }
    // An explicit none clears the text's own semantics but keeps its written test tag.
    val testId = state.slintTestId.value
    val semantics = if (state.accessibleRole.value == AccessibleRole.None) {
        Modifier.clearAndSetSemantics {
            if (testId.isNotEmpty()) this[SemanticsProperties.TestTag] = testId
        }
    } else {
        Modifier.slintSemantics(state).slintTestTag(state)
    }
    // Use the authored colour, or Material 3's on-surface colour when none is set.
    val color = (state.color.value as? SolidColor)?.value ?: MaterialTheme.colorScheme.onSurface
    // Wrapping follows Slint's wrap mode, whose default is no-wrap.
    val wraps = state.wrap.value != TextWrap.NoWrap
    // What: `style` is the inherited text style with this text's size, weight, tracking and linear advances.
    // Why: measurement uses the same style, so widths match Slint to the pixel and wrap decisions hold.
    val style = LocalTextStyle.current.copy(
        fontSize = state.fontSize.value.sp,
        fontWeight = FontWeight(state.fontWeight.value),
        letterSpacing = state.letterSpacing.value.sp,
        textMotion = TextMotion.Animated,
    )
    // Draw the characters.
    MaterialText(
        text = state.text.value,
        modifier = Modifier.alpha(state.opacity.value).then(semantics),
        color = color,
        style = style,
        textAlign = alignment,
        softWrap = wraps,
        maxLines = if (wraps) Int.MAX_VALUE else 1,
        overflow = if (state.overflow.value == TextOverflow.Elide) {
            ComposeTextOverflow.Ellipsis
        } else {
            ComposeTextOverflow.Clip
        },
    )
}

// What: `@Composable fun TouchArea(state)` answers taps and presses.
// Why: a touch area draws nothing; taps call its callback and presses update `pressed`.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TouchArea(state: TouchAreaState) { Box(Modifier.pointerInput { detectTapGestures(...) }) }
// ```
@Composable
fun TouchArea(state: TouchAreaState) {
    // A hidden touch area answers nothing.
    if (!state.visible.value) {
        return
    }
    // Authored semantics only when the source gave this touch area a role.
    val semantics = if (state.accessibleRole.value != null && state.accessibleRole.value != AccessibleRole.None) {
        Modifier.slintSemantics(state, fallbackAction = { state.clicked.f?.invoke() })
    } else {
        Modifier
    }
    // Fill the parent, listen for taps and apply semantics.
    Box(
        modifier = Modifier
            .fillMaxSize()
            .pointerInput(state.enabled.value) {
                detectTapGestures(
                    onPress = {
                        if (state.enabled.value) {
                            state.pressed.set(true)
                            state.pressedCallback.f?.invoke()
                            tryAwaitRelease()
                            state.pressed.set(false)
                            state.releasedCallback.f?.invoke()
                        }
                    },
                    onTap = {
                        if (state.enabled.value) {
                            state.clicked.f?.invoke()
                        }
                    },
                )
            }
            .then(semantics)
            .slintTestTag(state),
    )
}

// What: `@Composable fun Image(state)` draws a picture from the host's loader, or an empty box.
// Why: a picture's source and fit come from the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Image(state: ImageState) { Box(Modifier) }
// ```
@Composable
fun Image(state: ImageState) {
    // A hidden picture draws nothing; this subset draws an empty box when shown.
    if (!state.visible.value) {
        return
    }
    // Placeholder box keeps the picture's cell in the tree until a host loader is wired in.
    Box(modifier = Modifier.slintSemantics(state).slintTestTag(state))
}

// What: `@Composable fun Empty(state, content)` draws nothing and holds its children.
// Why: empty placeholders keep their children in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Empty(state: EmptyState, content) { Box { content() } }
// ```
@Composable
fun Empty(
    state: EmptyState,
    content: @Composable () -> Unit,
) {
    // An empty element has no drawing of its own.
    Box {
        content()
    }
}

// What: `@Composable fun SlintPlace(x, y, width, height, content)` places one element at its written bounds.
// Why: Slint's x, y, width and height are logical pixels relative to the parent.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintPlace(x, y, width, height, content) {
//   Box(Modifier.offset(x.dp, y.dp).then(size(width, height))) { content() }
// }
// ```
@Composable
fun SlintPlace(
    x: Float,
    y: Float,
    width: Float,
    height: Float,
    content: @Composable () -> Unit,
) {
    // Size only the axes the source gave a positive length.
    val sized = when {
        width > 0f && height > 0f -> Modifier.requiredSize(width.dp, height.dp)
        width > 0f -> Modifier.requiredWidth(width.dp)
        height > 0f -> Modifier.requiredHeight(height.dp)
        else -> Modifier
    }
    // Offset the cell at its physical top-left even when it is larger than its parent.
    Box(
        modifier = Modifier
            .absoluteOffset(x.dp, y.dp)
            .wrapContentSize(AbsoluteAlignment.TopLeft, unbounded = true)
            .then(sized),
    ) {
        content()
    }
}

// What: `fun textOf(value)` turns a value into text for a Slint string cast or concatenation.
// Why: Slint's casts and `+` with text print numbers without a trailing `.0`.
//
// In TS you'd write (pseudocode):
// ```ts
// function textOf(value: unknown): string { return typeof value === 'number' ? numberText(value) : String(value); }
// ```
fun textOf(value: Any?): String = when (value) {
    // A Float prints through the shared number formatter.
    is Float -> numberText(value)
    // An Int prints plainly.
    is Int -> value.toString()
    // Everything else uses Kotlin's string conversion.
    else -> value.toString()
}
