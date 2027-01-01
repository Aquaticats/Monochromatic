// Draws the generated DeckAsAButtonPanel for the conformance bench with invented content, on the window's canvas.
package examples.deck_as_a_button

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import dev.monochromatic.conformance.benchRobotoFlex
import dev.monochromatic.conformance.benchTextTable
import examples.deck_as_a_button.support.LocalSlintFontHost
import examples.deck_as_a_button.support.SlintTextScaleArea
import examples.deck_as_a_button.support.SlintFontHost

// What: `DeckAsAButtonExample` draws the generated DeckAsAButtonPanel with the bench palette, reading direction and text scale.
// Why: the bench compares what the generator draws with Slint's own drawing of the same DeckAsAButton with its deck body.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DeckAsAButtonExample(dark: boolean, rtl: boolean, textScale: number) { ... }
// ```
@Composable
fun DeckAsAButtonExample(dark: Boolean, rtl: Boolean, textScale: Float) {
    // The generated state carries the invented content of this screen.
    val screenState = remember(dark, rtl, textScale) {
        Theme.schemeOverride.set(if (dark) 2 else 1)
        DeckAsAButtonPanelState()
    }
    // The player's sizes take the bench's Sp table, matching Slint, and draw with font scale one so no letter grows twice.
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalSlintFontHost provides SlintFontHost { request -> benchRobotoFlex(request.axes.map { it.tag to it.value }) },
    ) {
        SlintTextScaleArea(
            density = density,
            table = benchTextTable(textScale),
            applyTable = { table -> Sp.to.value = table },
        ) {
            Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
                DeckAsAButtonPanel(screenState)
            }
        }
    }
}
