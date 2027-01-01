package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.semantics.Role` and `SemanticsProperties` read what TalkBack receives.
// Why: the generated Path and shadow examples carry an authored image role and label that must survive generation.
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
// What: `import androidx.compose.ui.test.*` brings the Compose rule, finders, assertions and matchers.
// Why: the test draws the generated examples and reads their screen-reader nodes on the real renderer.
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodes
import androidx.compose.ui.test.onNodeWithContentDescription
// What: the generated Path and drop-shadow screens and their state classes.
// Why: the tests draw the exact Kotlin the generator wrote from the two examples.
import dev.monochromatic.composeslints.screens.DropShadowSample
import dev.monochromatic.composeslints.screens.DropShadowSampleState
import dev.monochromatic.composeslints.screens.PathSample
import dev.monochromatic.composeslints.screens.PathSampleState
// What: the support enums and command list types held by those generated states.
// Why: the tests read back the bound fill rule, stroke settings and shadow properties.
import dev.monochromatic.composeslints.screens.support.FillRule
import dev.monochromatic.composeslints.screens.support.LineCap
import dev.monochromatic.composeslints.screens.support.LineJoin
// What: JUnit assertions and Robolectric annotations run the generated screens on the host JVM.
// Why: the generated Kotlin must compile, draw and expose its semantics under the real Compose renderer.
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `GeneratedPathAndShadowTest` draws the generated Path and drop-shadow examples.
// Why: a listener hears the authored image label and no click action, and the generated state holds each written
// Path and drop-shadow property.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedPathAndShadowTest {
    // What: `composeTestRule` hosts one generated screen in an empty activity.
    // Why: the Compose test rule draws it and exposes its screen-reader nodes.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `generatedPathReadsAsOneNamedImageWithNoClickAction` draws PathSample and reads its semantics.
    // Why: the marked Path is an image named "Chip glyph", the outline is decorative and neither becomes a button.
    @Test
    fun generatedPathReadsAsOneNamedImageWithNoClickAction() {
        // The generated state whose elements and bindings the Path view draws.
        val state = PathSampleState()
        // Draw the generated PathSample window.
        composeTestRule.setContent {
            PathSample(state)
        }
        composeTestRule.waitForIdle()
        // TalkBack finds the authored named image on the mark Path.
        val glyph = composeTestRule.onNodeWithContentDescription("Chip glyph")
        glyph.assertExists()
        glyph.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
        // Neither Path is a click or focus target.
        composeTestRule.onAllNodes(hasClickAction()).assertCountEquals(0)
        // Both paths keep their written paint and command bindings.
        assertEquals(FillRule.Evenodd, state.mark.fillRule.value)
        assertEquals(LineCap.Butt, state.outline.strokeLineCap.value)
        assertEquals(LineJoin.Round, state.outline.strokeLineJoin.value)
        assertEquals(6, state.outline.elements.value.size)
    }

    // What: `generatedDropShadowBindsItsFourPropertiesAndSpeaksItsLabel` draws DropShadowSample and reads its state.
    // Why: the rounded card keeps blur, offsets and colour and reads as one image with its authored label.
    @Test
    fun generatedDropShadowBindsItsFourPropertiesAndSpeaksItsLabel() {
        // The generated state whose card Rectangle binds the shadow properties.
        val state = DropShadowSampleState()
        // Draw the generated DropShadowSample window.
        composeTestRule.setContent {
            DropShadowSample(state)
        }
        composeTestRule.waitForIdle()
        // TalkBack finds the authored named image on the shadowed card.
        val card = composeTestRule.onNodeWithContentDescription("Lifted card")
        card.assertExists()
        card.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
        // The four shadow properties and the rounded corner keep their written values.
        assertEquals(8f, state.card.dropShadowBlur.value)
        assertEquals(2f, state.card.dropShadowOffsetX.value)
        assertEquals(3f, state.card.dropShadowOffsetY.value)
        assertEquals(0.4f, state.card.dropShadowColor.value.alpha, 0.01f)
        assertEquals(12f, state.card.borderRadius.value)
    }
}
