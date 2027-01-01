package screensonce.runtime

// What: `import androidx.compose.foundation.layout.Box` wraps a popup's or tip's content children.
// Why: a generated popup and tip draw their children at the top-left of a box that wraps their size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box

// What: `import androidx.compose.foundation.layout.wrapContentSize` lets the box take its children's size.
// Why: a popup with no authored width or height is as large as its content, as Slint's is.
//
// In TS you'd write (pseudocode):
// ```ts
// import { wrapContentSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.wrapContentSize

// What: `import androidx.compose.runtime.Composable` marks the content wrapper a composable.
// Why: generated popup and tooltip content views are composables that call it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.ui.AbsoluteAlignment` aligns content at the physical top left.
// Why: Slint children of a popup or tip are placed from the physical top-left corner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AbsoluteAlignment } from '@compose/ui';
// ```
import androidx.compose.ui.AbsoluteAlignment

// What: `import androidx.compose.ui.Modifier` configures the wrapping box.
// Why: the content box takes the wrap-content size modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `open class PopupWindowState` is one Slint PopupWindow's state: its open state, show(), close() and
// authored place, size and close policy.
// Why: a generated screen reads is-open and calls show() and close() from handlers and functions, while the
// popup's own bindings write its place, size and close policy into the Props below.
//
// In TS you'd write (pseudocode):
// ```ts
// class PopupWindowState {
//   open = new SlintPopupWindowState();
//   x = new Prop(0); y = new Prop(0); width = new Prop(0); height = new Prop(0);
//   closePolicy = new Prop(SlintPopupClosePolicy.CloseOnClick);
//   get isOpen() { return this.open.isOpen; }
//   show() { this.open.show(); }
//   close() { this.open.close(); }
// }
// ```
open class PopupWindowState {
    // What: `val open` holds SlintPopupWindowState's is-open and show()/close() functions.
    // Why: SlintPopupWindow takes this support state and closes it from its close policy and Escape.
    val open = SlintPopupWindowState()
    // Left edge of the popup in window logical pixels.
    val x = Prop(0f)
    // Top edge of the popup in window logical pixels.
    val y = Prop(0f)
    // Authored popup width in logical pixels; its binding is read when the popup opens.
    val width = Prop(0f)
    // Authored popup height in logical pixels; its binding is read when the popup opens.
    val height = Prop(0f)
    // Percent popup width binding, or NaN when the width is a length or absent.
    val widthPercent = Prop(Float.NaN)
    // Percent popup height binding, or NaN when the height is a length or absent.
    val heightPercent = Prop(Float.NaN)
    // The selected state machine when the popup writes states or transitions.
    var stateInfo: SlintStateMachine? = null
    // When a click or Escape closes the popup.
    val closePolicy = Prop<SlintPopupClosePolicy>(SlintPopupClosePolicy.CloseOnClick)

    // What: `val isOpen: Boolean` reads Slint's is-open output.
    // Why: a generated screen binds its own property to `popup.is-open`.
    val isOpen: Boolean
        get() = open.isOpen

    // What: `fun show()` opens the popup as Slint's show() function does.
    // Why: generated handlers and functions call it.
    fun show() {
        open.show()
    }

    // What: `fun close()` closes the popup as Slint's close() function does.
    // Why: generated handlers, functions and the popup's close policy call it.
    fun close() {
        open.close()
    }
}

// What: `@Composable fun SlintPopupContent(content)` wraps generated popup or tip children at the top left.
// Why: generated content views need one box whose size follows its children without naming Compose layout types.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintPopupContent(content: () -> Unit) {
//   Box(Modifier.wrapContentSize(AbsoluteAlignment.TopLeft, unbounded = true)) { content() }
// }
// ```
@Composable
fun SlintPopupContent(content: @Composable () -> Unit) {
    // A box that takes its children's size and lets a child larger than the window keep its authored size.
    Box(
        modifier = Modifier.wrapContentSize(AbsoluteAlignment.TopLeft, unbounded = true),
        contentAlignment = AbsoluteAlignment.TopLeft,
    ) {
        content()
    }
}
