// What: draws the player's generated SettingsPage and checks the Templates heading and first template row.
// Why: a listener sees the heading above two 72 px template rows, so neither may collapse to nothing.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box`, `fillMaxSize` and `requiredSize` give the screen the bench size.
// Why: the page fills a 411 by 891 logical pixel window as the conformance bench draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation-layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` supplies the app's text and colour defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider` and `LocalDensity` fix the density to the bench's logical pixel scale.
// Why: the player's sizes are in logical pixels and sp stays unscaled.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
// What: the generated SettingsPage and its invented template rows.
// Why: the test draws the exact Kotlin the generator wrote from the player's files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SettingsPage, SettingsPageState, S_SettingsTemplateRow } from './player';
// ```
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the drawn bounds a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, true, Rule, Test, RunWith } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `GeneratedSettingsPageTest` checks the first heading and first template row of Settings stand open.
// Why: the page loses both and shifts its sections up when their layout info collapses.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedSettingsPageTest {
    // What: `rule` hosts the generated page in an empty activity.
    // Why: the rule draws it and exposes each tagged element's drawn bounds.
    @get:Rule
    val rule = createComposeRule()

    // What: `logicalBounds` converts one drawn node's bounds to logical pixels.
    // Why: Slint's sizes are logical pixels and the test display density is three.
    private fun logicalBounds(node: SemanticsNode): FloatArray {
        val density = rule.density.density
        val bounds = node.boundsInRoot
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `templatesHeadingAndFirstRowKeepTheirSlintSizes` draws SettingsPage and reads both drawn boxes.
    // Why: a listener sees a 44 dp Templates heading and two 72 dp template rows 2 dp apart.
    @Test
    fun templatesHeadingAndFirstRowKeepTheirSlintSizes() {
        val state = SettingsPageState().apply {
            rows.set(
                listOf(
                    S_SettingsTemplateRow(label = "Track rows", line = "3:20 −1.0 dBTP", icon = "queue_music"),
                    S_SettingsTemplateRow(label = "Playing track", line = "1 of 4 −1.0 dBTP", icon = "play_circle"),
                ),
            )
            autoPlayText.set("Select first, then Play")
            textSizeSummary.set("20, 20, 14, 14")
            textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
            memorySummary.set("Automatic")
            appVolumePercent.set(80)
            volumeText.set("80%")
        }
        rule.setContent {
            val density = LocalDensity.current
            MaterialTheme {
                CompositionLocalProvider(LocalDensity provides Density(density.density, 1f)) {
                    Box(Modifier.fillMaxSize().requiredSize(411.dp, 891.dp)) {
                        SettingsPage(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        val heading = logicalBounds(rule.onNodeWithTag("templates-heading", useUnmergedTree = true).fetchSemanticsNode())
        assertTrue("Templates heading height was ${heading[3]}", heading[3] >= 43f)
        val rows = rule.onAllNodesWithTag("row-box", useUnmergedTree = true)
        val first = logicalBounds(rows[0].fetchSemanticsNode())
        val second = logicalBounds(rows[1].fetchSemanticsNode())
        assertTrue("first template row height was ${first[3]}", kotlin.math.abs(first[3] - 72f) <= 1.5f)
        assertEquals("first row top", (heading[1] + heading[3]).toDouble(), first[1].toDouble(), 1.5)
        assertEquals("second row top", (first[1] + first[3] + 2f).toDouble(), second[1].toDouble(), 1.5)
    }
}
