// Draws the generated AnimatedBench for the conformance bench, on the window's canvas.
package examples.animated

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
import examples.animated.support.LocalSlintFontHost
import examples.animated.support.SlintMotionHost
import examples.animated.support.SlintFontHost

// What: `AnimatedExample` draws the generated AnimatedBench with the bench palette, reading direction and text scale.
// Why: the bench checks that its Compose picture shows the rectangle after the 120 ms fade instead of its first frame.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function AnimatedExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun AnimatedExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the caption and the bench properties of this screen.
    // The generated caption sizes already follow the bench scale, so sp stays unscaled.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalDensity provides Density(density.density, 1f),
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintMotionHost {
        val screenState = remember(dark, rtl, textScale) {
            AnimatedBenchState().apply {
                benchDark.set(dark)
                benchRtl.set(rtl)
                benchTextScale.set(textScale)
            }
        }
        Box(Modifier.fillMaxSize().background(if (dark) Color(0xFF14181F) else Color(0xFFFFFFFF)), contentAlignment = AbsoluteAlignment.TopLeft) {
            AnimatedBench(screenState)
        }
        }
    }
}
