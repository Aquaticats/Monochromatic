// Draws the generated OpenPill as an icon only for the conformance bench, on the window's dark canvas.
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
import androidx.compose.ui.unit.Density

// What: `@Composable fun OpenPillIconOnly(dark, rtl, textScale)` draws generated OpenPill as an icon only.
// Why: the bench measures the icon-only pill at every text scale, palette and reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function OpenPillIconOnly(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun OpenPillIconOnly(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the bench properties the `.slint` file declares.
    val state = remember(dark, rtl, textScale,) {
        OpenPillState().apply {
            benchDark.set(dark,)
            benchRtl.set(rtl,)
            benchTextScale.set(textScale,)
            iconOnly.set(true,)
        }
    }
    // The example's font sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(LocalDensity provides Density(density.density, 1f,),) {
        Box(Modifier.fillMaxSize().background(Color(0xFF1C1C1C),), contentAlignment = AbsoluteAlignment.TopLeft,) {
            OpenPill(state,)
        }
    }
}
