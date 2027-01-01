// What: the scroll container local that lets a TouchArea's rejected wheel event scroll its parent by Slint's wheel
// delta, without Compose's Android scroll factor multiplying that delta.
// Why: Slint's Flickable and ListView move content-y by the wheel delta in logical pixels; Compose's LazyColumn
// multiplies the wheel by Android's scroll factor, so the same wheel moved the list several times too far.
package screensonce.runtime

// What: `androidx.compose.foundation.gestures.ScrollableState` and `scrollBy` scroll the parent container.
// Why: LazyListState and ScrollState both implement ScrollableState, and scrollBy moves one by a pixel delta.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ScrollableState, scrollBy } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.gestures.scrollBy
// What: `androidx.compose.runtime` provides the composable, the composition local and the remembered scope.
// Why: the wheel callback is shared with descendant TouchAreas through a composition local and scrolls in a coroutine.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, compositionLocalOf, remember, rememberCoroutineScope } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
// What: `kotlinx.coroutines.launch` starts the suspend scroll call from the wheel callback.
// Why: `scrollBy` suspends while it applies the scroll to the lazy list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { launch } from 'kotlinx.coroutines';
// ```
import kotlinx.coroutines.launch

// What: `LocalSlintWheelScroll` is the nearest scroll container's callback for a rejected TouchArea wheel event.
// Why: the nearest scrollable parent receives the wheel delta after the TouchArea under the pointer rejects it.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintWheelScroll = createContext<((deltaX: number, deltaY: number) => void) | null>(null);
// ```
internal val LocalSlintWheelScroll = compositionLocalOf<((Float, Float) -> Unit)?> { null }

// What: `SlintScrollContainer(state, content)` provides one scrollable parent's wheel callback to its children.
// Why: a TouchArea inside a list hands its rejected wheel event here so the list scrolls by Slint's logical delta.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintScrollContainer(state: ScrollableState, content: () -> void) {
//   const scope = rememberCoroutineScope();
//   const wheel = remember(state, scope) { (dx, dy) => { if (dy != 0) scope.launch(() => state.scrollBy(dy)); } };
//   return <LocalSlintWheelScroll.Provider value={wheel}>{content()}</LocalSlintWheelScroll.Provider>;
// }
// ```
@Composable
fun SlintScrollContainer(
    // The scrollable parent whose list content-y or scroll offset moves with the wheel.
    state: ScrollableState,
    // The scrollable content, normally a LazyColumn or a vertically scrolling Box.
    content: @Composable () -> Unit,
) {
    // The composition's coroutine scope for the suspend scroll call.
    val scope = rememberCoroutineScope()
    // The callback that scrolls this container by one wheel's pixel delta.
    val wheelScroll: (Float, Float) -> Unit = remember(state, scope) {
        { _: Float, deltaY: Float ->
            // Only the vertical delta moves this vertical scrollable; a horizontal wheel turn leaves it still.
            if (deltaY != 0f) {
                scope.launch {
                    state.scrollBy(deltaY)
                }
            }
            Unit
        }
    }
    CompositionLocalProvider(LocalSlintWheelScroll provides wheelScroll) {
        content()
    }
}
