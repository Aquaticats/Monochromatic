// Draws the generated VariantsPane for the conformance bench, on the window's canvas.
package examples.variants

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import dev.monochromatic.conformance.benchRobotoFlex
import examples.variants.support.LocalSlintFontHost
import examples.variants.support.SlintMotionHost
import examples.variants.support.SlintFontHost

// What: `VariantsExample` draws the generated VariantsPane with the bench palette and text scale.
// Why: the bench checks that its dark and 200 percent variants differ on both sides, so this screen stands in
// for the player's example wrappers while keeping their theme and text-size globals.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function VariantsExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun VariantsExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated pane reads the theme global, whose scheme this wrapper chooses.
    // The player's sizes pass through sp under the bench font scale, matching the Sp table Slint uses.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, textScale),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintMotionHost {
        val screenState = remember(dark, rtl, textScale) {
            Theme.schemeOverride.set(if (dark) 2 else 1)
            VariantsPaneState()
        }
        Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
            VariantsPane(screenState)
        }
        }
    }
}
