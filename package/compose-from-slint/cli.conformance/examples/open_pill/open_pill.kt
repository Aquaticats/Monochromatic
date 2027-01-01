// Draws the generated OpenPill with its label for the conformance bench, on the window's dark canvas.
package examples.open_pill

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What: `@Composable fun OpenPillLabeled(dark, rtl, textScale)` draws generated OpenPill with its label.
// Why: the bench measures the labeled pill at every text scale, palette and reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function OpenPillLabeled(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun OpenPillLabeled(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the bench properties the `.slint` file declares.
    val state = remember(dark, rtl, textScale,) {
        OpenPillState().apply {
            benchDark.set(dark,)
            benchRtl.set(rtl,)
            benchTextScale.set(textScale,)
            iconOnly.set(false,)
        }
    }
    // The example's font sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    // The Slint source mirrors the row itself through bench-rtl and layout-order, so generated Compose must not
    // mirror it a second time under the reading direction.
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f,),
        LocalLayoutDirection provides LayoutDirection.Ltr,
    ) {
        Box(Modifier.fillMaxSize().background(Color(0xFF1C1C1C),), contentAlignment = AbsoluteAlignment.TopLeft,) {
            OpenPill(state,)
        }
    }
}
