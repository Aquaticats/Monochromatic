// Temporary probe to print which kept layout sizes go stale after the help appears.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import dev.monochromatic.composeslints.player.support.RectangleState
import dev.monochromatic.composeslints.player.support.SlintBoxCell
import dev.monochromatic.composeslints.player.support.SlintMeasurement
import dev.monochromatic.composeslints.player.support.SlintPropEvaluations
import dev.monochromatic.composeslints.player.support.SlintVerticalLayout
import dev.monochromatic.composeslints.player.support.VerticalLayoutState
import dev.monochromatic.composeslints.player.support.keptDerivedState
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Probe test. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h1200dp-mdpi")
class GeneratedTemplateEditorProbeTest {
    /** Rule. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Prints kept sizes. */
    @Test
    fun probeNestedDerivedMeasure() {
        val leaf = mutableStateOf(0)
        val inner = derivedStateOf { leaf.value + 1 }
        val middle = derivedStateOf { inner.value + 1 }
        val outer = derivedStateOf { middle.value + 1 }
        val k1 = keptDerivedState { leaf.value + 10 }
        val k2 = keptDerivedState { k1.value + 1 }
        val k3 = keptDerivedState { k2.value + 1 }
        val k4 = keptDerivedState { k3.value + 1 }
        val k5 = keptDerivedState { k4.value + 1 }
        var innerMeasures = 0
        var outerMeasures = 0
        var k1Measures = 0
        var k3Measures = 0
        var seenInner = 0
        var seenOuter = 0
        var seenK1 = 0
        var seenK3 = 0
        composeTestRule.setContent {
            Layout(
                modifier = Modifier,
                content = {},
            ) { _, constraints ->
                innerMeasures += 1
                outerMeasures += 1
                k1Measures += 1
                k3Measures += 1
                seenInner = inner.value
                seenOuter = outer.value
                seenK1 = k1.value
                seenK3 = k3.value
                layout(constraints.minWidth, constraints.minHeight) {}
            }
        }
        composeTestRule.waitForIdle()
        println("PROBE nested before: inner=$innerMeasures outer=$outerMeasures k1=$k1Measures k3=$k3Measures seen=$seenInner/$seenOuter/$seenK1/$seenK3")
        composeTestRule.runOnIdle { leaf.value = 5 }
        composeTestRule.waitForIdle()
        println("PROBE nested after: inner=$innerMeasures outer=$outerMeasures k1=$k1Measures k3=$k3Measures seen=$seenInner/$seenOuter/$seenK1/$seenK3")
    }

    /** Prints kept sizes of a nested Slint layout chain. */
    @Test
    fun probeSlintChain() {
        val leaf = mutableStateOf(20f)
        val rect = RectangleState().apply { height.bind { leaf.value } }
        val level2 = VerticalLayoutState().apply {
            cells = { listOf(SlintBoxCell(source = rect)) }
        }
        val level3 = VerticalLayoutState().apply {
            cells = { listOf(SlintBoxCell(source = level2)) }
        }
        val level4 = VerticalLayoutState().apply {
            cells = { listOf(SlintBoxCell(source = level3)) }
        }
        val level5 = VerticalLayoutState().apply {
            cells = { listOf(SlintBoxCell(source = level4)) }
        }
        composeTestRule.setContent {
            Box(Modifier.requiredSize(360.dp, 800.dp)) {
                Box(Modifier.fillMaxWidth().wrapContentHeight(unbounded = true)) {
                    SlintVerticalLayout(state = level5) {
                        Cell(source = level4) {
                            SlintVerticalLayout(state = level4) {
                                Cell(source = level3) {
                                    SlintVerticalLayout(state = level3) {
                                        Cell(source = level2) {
                                            SlintVerticalLayout(state = level2) {
                                                Cell(source = rect) {}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        println("PROBE chain before: l5=${level5.assignedHeight} l4=${level4.assignedHeight} l3=${level3.assignedHeight} l2=${level2.assignedHeight} rect=${rect.assignedHeight}")
        composeTestRule.runOnIdle { leaf.value = 80f }
        composeTestRule.waitForIdle()
        println("PROBE chain after: l5=${level5.assignedHeight} l4=${level4.assignedHeight} l3=${level3.assignedHeight} l2=${level2.assignedHeight} rect=${rect.assignedHeight}")
    }

    /** Prints kept sizes. */
    @Test
    fun probe() {
        val state = TemplateEditorState()
        state.title.set("Track rows")
        state.text.set("\$tf(mi(len), m:ss)\$")
        state.helpSignature.set("tf(seconds, [format])")
        state.helpDescription.set(
            "The format of the seconds field, such as m:ss or mm:ss, with enough words to wrap across several lines " +
                "at this width and make the help block taller than the reserved room under the field. It keeps going " +
                "so the help sentence's last line sits below the old height of the room under the field.",
        )
        state.hasHelp.set(false)
        SlintMeasurement.reset()
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(360.dp, 800.dp)) {
                    TemplateEditor(state, Modifier.fillMaxSize())
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            SlintMeasurement.stop()
            println("PROBE before: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} body kept infoV(360)=${state.body.infoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value} contentWidth=${state.flick.contentWidth.value}")
            println("PROBE ids: body=${System.identityHashCode(state.body)} flick=${System.identityHashCode(state.flick)} row2=${System.identityHashCode(state.rowClearOfLyingFold2)} fieldFold=${System.identityHashCode(state.fieldFold)} pageBodyPadding=${System.identityHashCode(state.pageBodyPadding)} fieldBox=${System.identityHashCode(state.fieldBox)} supportArea=${System.identityHashCode(state.supportArea)} helpBlock=${System.identityHashCode(state.helpBlock)} helpDesc=${System.identityHashCode(state.helpDescription1)} helpSig=${System.identityHashCode(state.helpSignature1)} helpSigParts=${System.identityHashCode(state.helpSignatureParts)} headingFold=${System.identityHashCode(state.fieldsHeadingFold)} headingContent=${System.identityHashCode(state.fieldsHeadingContent)} headingText=${System.identityHashCode(state.headingText)} row3=${System.identityHashCode(state.rowClearOfLyingFold3)} mist=newline")
            SlintMeasurement.reset()
        }
        composeTestRule.runOnIdle { state.hasHelp.set(true) }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            SlintMeasurement.stop()
            println("PROBE after kept: compositions=${SlintMeasurement.compositionCounts()} derived=${SlintMeasurement.derivedStates} reads=${SlintMeasurement.stateReads} late=${SlintMeasurement.lateWrites}")
            println("PROBE after kept: assigned body=${state.body.assignedHeight} row2=${state.rowClearOfLyingFold2.assignedHeight} fieldFold=${state.fieldFold.assignedHeight} pageBodyPadding=${state.pageBodyPadding.assignedHeight} supportArea=${state.supportArea.assignedHeight} helpBlock=${state.helpBlock.assignedHeight} headingFold=${state.fieldsHeadingFold.assignedHeight} headingContent=${state.fieldsHeadingContent.assignedHeight}")
            println("PROBE after kept: supportHeight read=${state.supportingHeight.value} body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value}")
            println("PROBE after kept: help bounds=${composeTestRule.onNodeWithTag("help-description", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} heading bounds=${composeTestRule.onNodeWithText("Fields", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot}")
            println("PROBE after kept: support-area=${composeTestRule.onNodeWithTag("support-area", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} field-fold=${composeTestRule.onNodeWithTag("field-fold", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} body=${composeTestRule.onNodeWithTag("body", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} help-block=${composeTestRule.onNodeWithTag("help-block", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot}")
        }
        composeTestRule.runOnIdle {
            SlintPropEvaluations.keepsLayoutInfo = false
            println("PROBE after fresh: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value} helpBlock infoV(328)=${state.helpBlock.intrinsicInfoV(328f).preferred}")
            SlintPropEvaluations.keepsLayoutInfo = true
        }
    }
}
