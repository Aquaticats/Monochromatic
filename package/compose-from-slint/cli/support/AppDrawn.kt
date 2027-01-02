// What: the root wrappers around an app-drawn component's own composable.
// Why: an app-drawn component keeps the written root's size, visibility, semantics and focus scope while the app
// draws the inside with its own Compose code.
package screensonce.runtime

// What: `import androidx.compose.foundation.layout.fillMaxSize` lets the app's box fill the root's box.
// Why: the root wrapper already has the solved cell size, and the app's drawing takes that whole box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What: `import androidx.compose.runtime.Composable` marks the support wrappers as drawn functions.
// Why: generated app-drawn wrappers call them inside composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.ui.Modifier` carries the solved cell size and caller modifiers.
// Why: the support wrappers pass the parent's modifier into the root views.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `SLINT_APP_DRAWN_MODIFIER` is the one modifier every app-drawn root fills its wrapper with.
// Why: an app-drawn composable that receives the same modifier instance is skipped when its own inputs did not change.
//
// In TS you'd write (pseudocode):
// ```ts
// const SLINT_APP_DRAWN_MODIFIER = fillMaxSize();
// ```
private val SLINT_APP_DRAWN_MODIFIER: Modifier = Modifier.fillMaxSize()

// What: `fun slintAppDrawnModifier()` returns the modifier the app's drawing should fill.
// Why: an app-drawn box that applies it fills the wrapper's solved size without knowing layout details.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintAppDrawnModifier(): Modifier { return SLINT_APP_DRAWN_MODIFIER; }
// ```
fun slintAppDrawnModifier(): Modifier = SLINT_APP_DRAWN_MODIFIER

// What: `@Composable fun SlintAppDrawn(state, modifier, content)` wraps an app-drawn component with a plain root.
// Why: a rectangle-like root keeps its background, clip, semantics, visibility and assigned size around the app.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintAppDrawn(state: ItemState, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
//   SlintComponent(state = state, modifier = modifier, content = content);
// }
// ```
@Composable
fun SlintAppDrawn(
    // The component root's properties and assigned size.
    state: ItemState,
    // The modifiers from the cell or place around this root.
    modifier: Modifier = Modifier,
    // The app's own Compose drawing.
    content: @Composable () -> Unit,
) {
    // The plain root draws background, clip, semantics and size around the app's content.
    SlintComponent(state = state, modifier = modifier, content = content)
}

// What: `@Composable fun SlintAppDrawnFocusScope(state, orderPath, modifier, content)` wraps an app-drawn focus scope.
// Why: the component root must stay a focus stop in the file's keyboard order while the app draws its inside.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintAppDrawnFocusScope(state: SlintFocusScopeElementState, orderPath: List<Int>?, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
//   FlushSlintChanges();
//   SlintFocusScopeElement(state = state, orderPath = orderPath, modifier = modifier, content = content);
// }
// ```
@Composable
fun SlintAppDrawnFocusScope(
    // The focus scope root's properties, callbacks and real support state.
    state: SlintFocusScopeElementState,
    // The declaration-order path that keeps Tab order across calls, branches and rows.
    orderPath: List<Int>? = null,
    // The modifiers from the cell or place around this root.
    modifier: Modifier = Modifier,
    // The app's own Compose drawing.
    content: @Composable () -> Unit,
) {
    // Queued changed callbacks run after this composition completes.
    FlushSlintChanges()
    // The real focus support keeps focus, keys and Tab order around the app's content.
    SlintFocusScopeElement(state = state, orderPath = orderPath, modifier = modifier, content = content)
}

// What: `@Composable fun SlintAppDrawnTouchArea(state, modifier, content)` wraps an app-drawn touch area.
// Why: the root keeps its written pointer and accessibility state while the app draws its inside.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintAppDrawnTouchArea(state: SlintTouchAreaElementState, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
//   SlintTouchAreaElement(state = state, modifier = modifier, content = content);
// }
// ```
@Composable
fun SlintAppDrawnTouchArea(
    // The touch area root's properties, callbacks and real support state.
    state: SlintTouchAreaElementState,
    // The modifiers from the cell or place around this root.
    modifier: Modifier = Modifier,
    // The app's own Compose drawing.
    content: @Composable () -> Unit,
) {
    // The real touch support keeps presses, hover and clicks around the app's content.
    SlintTouchAreaElement(state = state, modifier = modifier, content = content)
}
