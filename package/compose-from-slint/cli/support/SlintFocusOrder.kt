// What: the declaration-order path a generated screen carries into child components, so a focus scope can keep its
// place in the file across component calls, if branches and repeated rows.
// Why: the focus host orders scopes by this path instead of composition time, where a late if branch or a scrolled row
// would otherwise take a place after later siblings.
package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the path-providing composable.
// Why: generated component calls pass a prefix to the component composable inside composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.CompositionLocalProvider` provides a value down the composition tree.
// Why: a child component composable reads its parent's static path without an extra parameter on its public signature.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.runtime.compositionLocalOf` creates a composition-local value with a default.
// Why: a top-level screen with no path above starts at the empty path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { compositionLocalOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.compositionLocalOf

// What: `LocalSlintFocusOrder` is the declaration-order path of the component being composed.
// Why: a generated component reads it as the base of every focus scope path it builds.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFocusOrder = createContext<number[]>([]);
// ```
val LocalSlintFocusOrder = compositionLocalOf<List<Int>> { emptyList() }

// What: `@Composable fun SlintFocusOrderScope(order, content)` provides one declaration-order path to a child
// component's composable.
// Why: a component used as an element takes its place among its parent's children while its own file order follows below.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintFocusOrderScope(order: number[], content: () => void) {
//   return <LocalSlintFocusOrder.Provider value={order}>{content()}</LocalSlintFocusOrder.Provider>;
// }
// ```
@Composable
fun SlintFocusOrderScope(
    // The child component's path, parent path plus its child index segments.
    order: List<Int>,
    // The child component call whose scopes read this path.
    content: @Composable () -> Unit,
) {
    // A scope already under the same declaration path needs no second provider.
    if (LocalSlintFocusOrder.current == order) {
        content()
        return
    }
    // Count the local this scope provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(1)
    CompositionLocalProvider(LocalSlintFocusOrder provides order) {
        content()
    }
}
