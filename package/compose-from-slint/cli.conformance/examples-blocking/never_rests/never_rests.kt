// Draws the generated NeverRestsBench for the conformance bench, on the window's canvas.
package examples.never_rests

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
import dev.monochromatic.conformance.benchRobotoFlex
import examples.never_rests.support.LocalSlintFontHost
import examples.never_rests.support.SlintMotionHost
import examples.never_rests.support.SlintFontHost

// What: `NeverRestsExample` draws the generated NeverRestsBench with the bench palette, reading direction and text scale.
// Why: its animation-tick() makes the Compose frame loop keep requesting frames, so the bench must draw it without
// waiting for the screen to rest and must still draw the screens after it.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function NeverRestsExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun NeverRestsExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the bench properties of this screen.
    // The caption and rectangle keep their written sizes, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintMotionHost {
        val screenState = remember(dark, rtl, textScale) {
            NeverRestsBenchState().apply {
                benchDark.set(dark)
                benchRtl.set(rtl)
                benchTextScale.set(textScale)
            }
        }
        Box(Modifier.fillMaxSize().background(Color(0xFFFFFFFF)), contentAlignment = AbsoluteAlignment.TopLeft) {
            NeverRestsBench(screenState)
        }
        }
    }
}
