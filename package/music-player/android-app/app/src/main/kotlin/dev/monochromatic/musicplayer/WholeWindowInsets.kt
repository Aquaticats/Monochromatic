// What:     `package dev.monochromatic.musicplayer` places the window's system clearances beside the host that calls
//           it.
// Why:      the window reads the bars, camera cutout and keyboard from its generated properties; Android measures them
//           from
//           window insets, and the desktop leaves them all zero.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.layout.WindowInsets`, `displayCutout`, `ime`, `navigationBars`,
//           `safeDrawing` and `union` name the system areas the window keeps clear of.
// Why:      the shared window has no Compose modifiers of its own, so the host measures each edge and the keyboard
//           here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsets, displayCutout, ime, navigationBars, safeDrawing, union } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.union

// What:     `import androidx.compose.runtime.Composable` marks the host function that reads Compose locals.
// Why:      the insets and the reading direction come from the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.SideEffect` runs the writes after a successful composition.
// Why:      a generated property must not be written while Compose draws, or the writer depends on its own state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from '@compose/runtime';
// ```

// What:     `import androidx.compose.ui.platform.LocalDensity` converts physical inset pixels to logical pixels.
// Why:      the shared window's lengths are Slint logical pixels, which are dp on Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` reads whether the window reads right to left.
// Why:      the left and right safe edges follow the reading direction when Android reports them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalLayoutDirection } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `@Composable internal fun wholeWindowInsets(window)` hands the window its four safe edges and the keyboard
//           height.
// Why:      every pane and page of the shared window pads itself with these properties where the hand-written frame
//           did;
//           the desktop leaves the defaults at zero.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowInsets(window: WholeWindow): void {
//   const safeDrawing = WindowInsets.safeDrawing;
//   const bars = WindowInsets.navigationBars.union(WindowInsets.displayCutout);
//   const keyboard = WindowInsets.ime;
//   useEffect(() => {
//     window.state.safeTop.value = safeDrawing.top;
//     window.state.safeRight.value = safeDrawing.right;
//     window.state.safeBottom.value = bars.bottom;
//     window.state.safeLeft.value = safeDrawing.left;
//     window.state.keyboardHeight.value = keyboard.bottom;
//   });
// }
// ```
/** Measures the window's system bars, camera cutout and keyboard, and writes them into [window] after composition. */
@Composable
internal fun wholeWindowInsets(
    // The generated window whose clearance properties this part fills.
    window: WholeWindow,
) {
    CompositionTestHook.record("wholeWindowInsets")
    /** Device density and system text scale of this window. */
    val density = LocalDensity.current
    /** Reading direction of this window. */
    val direction = LocalLayoutDirection.current
    /** Room the status bar and camera cutout keep at the top. */
    val safeTop: Float = WindowInsets.safeDrawing.getTop(density) / density.density
    /** Room the navigation bar and cutout keep at the bottom, without the keyboard. */
    val safeBottom: Float =
        WindowInsets.navigationBars.union(WindowInsets.displayCutout).getBottom(density) / density.density
    /** Room the system bars and cutout keep at the reading start edge. */
    val safeLeft: Float = WindowInsets.safeDrawing.getLeft(density, direction) / density.density
    /** Room the system bars and cutout keep at the reading end edge. */
    val safeRight: Float = WindowInsets.safeDrawing.getRight(density, direction) / density.density
    /** Height of the on-screen keyboard at the window's foot. */
    val keyboardHeight: Float = WindowInsets.ime.getBottom(density) / density.density
    // Copy what changed after composition, never while it runs.
    handToWindow("insets") {
        window.state.safeTop.setIfChanged(safeTop)
        window.state.safeRight.setIfChanged(safeRight)
        window.state.safeBottom.setIfChanged(safeBottom)
        window.state.safeLeft.setIfChanged(safeLeft)
        window.state.keyboardHeight.setIfChanged(keyboardHeight)
    }
}
