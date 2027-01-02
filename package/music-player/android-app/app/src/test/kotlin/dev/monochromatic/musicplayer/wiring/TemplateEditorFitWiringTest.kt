// Wiring cases of the template editor's fit at the two text scales and at a narrow and a wide window, rendered for
// real under Robolectric: a long template, a long mistake sentence and the help line wrap inside the pane, stay above
// the Fields heading, and every field row keeps its label clear of its insert call.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `templateEditor` and the state it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.TemplateEditorActions
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.templateEditor
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Device qualifiers of the rendered surface: wide enough to hold both pane widths at one pixel per dp. */
private const val FIT_QUALIFIER = "w1110dp-h1200dp-mdpi"

/** Width in dp of a narrow phone window. */
private const val NARROW_PANE_WIDTH_DP: Float = 360f

/** Width in dp of the unfolded inner display. */
private const val WIDE_PANE_WIDTH_DP: Float = 851f

/** Ordinary text scale. */
private const val ORDINARY_TEXT_SCALE: Float = 1f

/** Largest text scale Android offers, used by the 200 percent wiring cases. */
private const val LARGE_TEXT_SCALE: Float = 2f

/** Slack in dp for two sizes that must be equal; a pixel is a dp here. */
private const val FIT_SLACK_DP: Float = 0.6f

/** Template text long enough to wrap onto several lines at the widest pane. */
private const val LONG_TEMPLATE: String =
    "\$mi(title)\$ - \$mi(file)\$ - \$mi(folder)\$ - \$mi(path)\$ - \$tf(mi(len), m:ss)\$ - \$mi(peak)\$ " +
        "and a long stretch of literal text that wraps across the template field at both window widths and at the " +
        "largest text scale Android offers. It keeps going until the field has to take more than one line, so a " +
        "font whose letters change width cannot hide a line that no longer fits."

/** A template with one unknown field name long enough that its mistake sentence wraps at both widths. */
private const val LONG_MISTAKE_TEMPLATE: String =
    "\$mi(a_field_name_that_is_much_longer_than_any_real_field_name_and_keeps_going_so_the_mistake_sentence_" +
        "has_to_wrap_at_both_window_widths_and_at_the_largest_text_scale_android_offers_to_show_its_whole_sentence)\$"

/** Valid template whose caret sits inside tf's format argument, showing the signature and its sentence. */
private const val HELP_TEMPLATE: String = "\$tf(mi(len), m:ss)\$"

/** Caret position inside the format argument of [HELP_TEMPLATE], between the colon and the s. */
private const val HELP_CARET: Int = 15

/** A template that fills three lines of the field on the phone. */
private const val THREE_LINE_TEMPLATE: String =
    "A template that takes three lines: \$mi(title)\$ then \$mi(file)\$ then \$mi(folder)\$ and more words to reach " +
        "the third line."

/** Width in dp of a phone window, used by the three-line field case. */
private const val PHONE_PANE_WIDTH_DP: Float = 411f

/** Line height in dp of a body-large line at ordinary text scale, Android's Material role. */
private const val BODY_LARGE_LINE_DP: Float = 24f

/** Empty editor actions: the rendered cases only read the layout. */
private val NO_ACTIONS: TemplateEditorActions = TemplateEditorActions(
    onEdit = { },
    onFocusChanged = { },
    onInsertField = { },
    onReset = { },
    onBack = { },
)

// What:     `class TemplateEditorFitWiringTest` groups the cases of the editor's wrapped text at both text scales.
// Why:      D143 makes the editor draw in the app's normal text font; the layout must still hold at 100 and 200
//           percent text in a narrow and a wide window.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("template editor fit", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders [templateEditor] at a chosen pane width and text scale and reads its text boxes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = FIT_QUALIFIER)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TemplateEditorFitWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The state, width and text scale one case changes between its arms. */
    private class Scene(
        /** Editor state shown in this arm. */
        val state: MutableState<TemplateEditorState>,
        /** Pane width in dp shown in this arm. */
        val width: MutableState<Float>,
        /** Font scale shown in this arm. */
        val scale: MutableState<Float>,
    )

    /** Sets the editor content once, because a Compose test rule accepts one setContent call per test. */
    private fun showScene(state: TemplateEditorState, widthDp: Float, fontScale: Float): Scene {
        /** The mutable inputs each arm rewrites. */
        val scene = Scene(mutableStateOf(state), mutableStateOf(widthDp), mutableStateOf(fontScale))
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = scene.scale.value)) {
                MaterialTheme {
                    Box(modifier = Modifier.width(scene.width.value.dp).fillMaxHeight()) {
                        templateEditor(state = scene.state.value, actions = NO_ACTIONS, fold = flatCrease())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        return scene
    }

    /** Bounds in dp of the first node matching [matcher]. */
    private fun boundsOf(matcher: SemanticsMatcher, useUnmergedTree: Boolean = true): DpRect =
        composeTestRule.onAllNodes(matcher, useUnmergedTree = useUnmergedTree)[0].getUnclippedBoundsInRoot()

    /** Drawn text layout of [node], read through its semantics action. */
    private fun layoutOf(node: SemanticsNode): TextLayoutResult {
        /** Layout results the action fills. */
        val results: MutableList<TextLayoutResult> = mutableListOf()
        /** Text layout action of the node, or null when it draws no text. */
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            ?: error("node has no text layout result action")
        require(action.invoke(results)) { "text layout result action refused" }
        return results.single()
    }

    /** Asserts [bounds] lies inside the pane of [widthDp] horizontally. */
    private fun assertInsidePane(bounds: DpRect, widthDp: Float, label: String, context: String) {
        assertTrue("$label starts at ${bounds.left.value}, before the pane ($context)",
            bounds.left.value >= -FIT_SLACK_DP)
        assertTrue("$label ends at ${bounds.right.value}, past the pane width $widthDp ($context)",
            bounds.right.value <= widthDp + FIT_SLACK_DP)
    }

    /** Editor state holding one template text, with the caret at [caret]. */
    private fun stateWith(text: String, caret: Int, focused: Boolean = false): TemplateEditorState =
        TemplateEditorState.initial(emptyList())
            .withEdit(TemplateEditorEdit(text = text, selectionStart = caret, selectionEnd = caret))
            .withFocus(focused)

    /** Widths and scales every fit case runs: narrow and wide, ordinary and largest text. */
    private fun arms(): List<Pair<Float, Float>> = listOf(
        NARROW_PANE_WIDTH_DP to ORDINARY_TEXT_SCALE,
        NARROW_PANE_WIDTH_DP to LARGE_TEXT_SCALE,
        WIDE_PANE_WIDTH_DP to ORDINARY_TEXT_SCALE,
        WIDE_PANE_WIDTH_DP to LARGE_TEXT_SCALE,
    )

    /** A long template grows the field, wraps inside the pane and stays above the Fields heading. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongTemplateFitsAtBothTextScales() {
        /** The state this case shows in every arm. */
        val state = stateWith(LONG_TEMPLATE, LONG_TEMPLATE.length)
        /** The mutable content the case renders once. */
        val first = arms().first()
        val scene = showScene(state, first.first, first.second)
        for ((width, scale) in arms()) {
            /** The arm named in each failure message. */
            val context = "width $width dp, scale $scale"
            scene.state.value = state
            scene.width.value = width
            scene.scale.value = scale
            composeTestRule.waitForIdle()
            /** Bounds of the text field that holds the template. */
            val field = boundsOf(hasSetTextAction())
            assertInsidePane(field, width, "the template field", context)
            assertTrue("a long template grows the field past one line ($context): ${field.bottom.value - field.top.value} dp",
                field.bottom.value - field.top.value > 56f * scale)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            assertTrue("the Fields heading at ${heading.top.value} stays below the field ending at ${field.bottom.value} ($context)",
                heading.top.value >= field.bottom.value - FIT_SLACK_DP)
        }
    }

    /** A long mistake sentence wraps inside the pane and stays above the Fields heading. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMistakeLineFitsAtBothTextScales() {
        /** The invalid template state whose mistake sentence wraps. */
        val state = stateWith(LONG_MISTAKE_TEMPLATE, LONG_MISTAKE_TEMPLATE.length)
        assertTrue("the unknown field makes a mistake line", state.mistakeLines.isNotEmpty())
        /** The mutable content the case renders once. */
        val first = arms().first()
        val scene = showScene(state, first.first, first.second)
        for ((width, scale) in arms()) {
            /** The arm named in each failure message. */
            val context = "width $width dp, scale $scale"
            scene.state.value = state
            scene.width.value = width
            scene.scale.value = scale
            composeTestRule.waitForIdle()
            /** Bounds of the mistake sentence. */
            val mistake = boundsOf(hasText("has no field called", substring = true))
            assertInsidePane(mistake, width, "the mistake sentence", context)
            assertTrue("the long mistake sentence wraps ($context): ${mistake.bottom.value - mistake.top.value} dp",
                mistake.bottom.value - mistake.top.value > 16f * scale)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            assertTrue("the Fields heading stays below the mistake ending at ${mistake.bottom.value} ($context)",
                heading.top.value >= mistake.bottom.value - FIT_SLACK_DP)
        }
    }

    /** The help signature and sentence stay inside the pane, wrapped, above the Fields heading. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpLineFitsAtBothTextScales() {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        /** The help the editor shows for that caret. */
        val help = state.help ?: error("the caret inside tf( shows help")
        /** The mutable content the case renders once. */
        val first = arms().first()
        val scene = showScene(state, first.first, first.second)
        for ((width, scale) in arms()) {
            /** The arm named in each failure message. */
            val context = "width $width dp, scale $scale"
            scene.state.value = state
            scene.width.value = width
            scene.scale.value = scale
            composeTestRule.waitForIdle()
            /** Bounds of the signature line. */
            val signature = boundsOf(hasContentDescription(help.signature))
            assertInsidePane(signature, width, "the help signature", context)
            /** Bounds of the argument sentence under it. */
            val description = boundsOf(hasText(help.description))
            assertInsidePane(description, width, "the help sentence", context)
            assertTrue("the help sentence has a line ($context): ${description.bottom.value - description.top.value} dp",
                description.bottom.value - description.top.value >= 16f * scale - FIT_SLACK_DP)
            assertTrue("the sentence sits under the signature ($context)",
                description.top.value >= signature.bottom.value - FIT_SLACK_DP)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            assertTrue("the Fields heading stays below the help ending at ${description.bottom.value} ($context)",
                heading.top.value >= description.bottom.value - FIT_SLACK_DP)
        }
    }

    /** PROBE temporary: prints row bounds at 360 dp, 100 percent. */
    @Test(timeout = CASE_LIMIT_MS)
    fun probeRows() {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        showScene(state, NARROW_PANE_WIDTH_DP, ORDINARY_TEXT_SCALE)
        for (tag in listOf("field-fold", "support-area", "help-block", "fields-heading-fold")) {
            /** Nodes with that tag. */
            val nodes = composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
            println("PROBE tag $tag " + if (nodes.fetchSemanticsNodes().isEmpty()) "none" else "${nodes[0].getUnclippedBoundsInRoot()}")
        }
    }

    /** A mistake state probe. */
    @Test(timeout = CASE_LIMIT_MS)
    fun probeMistakeRows() {
        /** The invalid template state. */
        val state = stateWith(LONG_MISTAKE_TEMPLATE, LONG_MISTAKE_TEMPLATE.length)
        showScene(state, NARROW_PANE_WIDTH_DP, ORDINARY_TEXT_SCALE)
        for (tag in listOf("field-fold", "support-area", "mistake-column", "fields-heading-fold")) {
            /** Nodes with that tag. */
            val nodes = composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
            println("PROBE2 tag $tag " + if (nodes.fetchSemanticsNodes().isEmpty()) "none" else "${nodes[0].getUnclippedBoundsInRoot()}")
        }
        /** Bounds of the mistake sentence. */
        val mistake = boundsOf(hasText("has no field called", substring = true))
        println("PROBE2 mistake $mistake")
    }

    /** A three-line template keeps all three lines inside the field box. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aThreeLineTemplateFitsInsideTheFieldBox() {
        /** The state whose template takes three lines at the phone width. */
        val state = stateWith(THREE_LINE_TEMPLATE, THREE_LINE_TEMPLATE.length)
        showScene(state, PHONE_PANE_WIDTH_DP, ORDINARY_TEXT_SCALE)
        /** Bounds of the box that outlines the template field. */
        val box = composeTestRule.onAllNodes(hasTestTag("field-box"), useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        /** The draggable text field node. */
        val fieldNode = composeTestRule.onNode(hasSetTextAction())
        /** Drawn text layout of the template field. */
        val layout = layoutOf(fieldNode.fetchSemanticsNode())
        assertEquals("the template takes three lines", 3, layout.lineCount)
        /** Bounds of the text field inside the outline. */
        val field = fieldNode.getUnclippedBoundsInRoot()
        /** Height of the drawn text block in dp. */
        val textDp = layout.size.height / composeTestRule.density.density
        /** Height of the field box in dp. */
        val boxHeight = box.bottom.value - box.top.value
        assertTrue(
            "the three lines ($textDp dp) stay inside the field (${field.bottom.value - field.top.value} dp)",
            textDp <= field.bottom.value - field.top.value + FIT_SLACK_DP,
        )
        assertTrue("the field box is $boxHeight dp for $textDp dp of text", boxHeight >= textDp + FIT_SLACK_DP)
    }

    /** The help sentence lines use Android's body-small line height, not the font's natural one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpSentenceKeepsItsBodySmallLineHeight() {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        showScene(state, PHONE_PANE_WIDTH_DP, ORDINARY_TEXT_SCALE)
        /** Drawn layout of the help sentence. */
        val layout = layoutOf(
            composeTestRule.onNode(hasText(state.help?.description ?: ""), useUnmergedTree = true).fetchSemanticsNode(),
        )
        /** One line's drawn height in dp. */
        val lineHeightDp = layout.size.height.toFloat() / layout.lineCount / composeTestRule.density.density
        assertEquals("help sentence line height", 16f, lineHeightDp, FIT_SLACK_DP)
    }

    /** The drawn text block uses Android's body-large line height. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateFieldKeepsItsBodyLargeLineHeight() {
        /** The state whose template takes three lines at the phone width. */
        val state = stateWith(THREE_LINE_TEMPLATE, THREE_LINE_TEMPLATE.length)
        showScene(state, PHONE_PANE_WIDTH_DP, ORDINARY_TEXT_SCALE)
        /** Drawn text layout of the template field. */
        val layout = layoutOf(composeTestRule.onNode(hasSetTextAction()).fetchSemanticsNode())
        assertEquals("the template takes three lines", 3, layout.lineCount)
        /** One line's drawn height in dp. */
        val lineHeightDp = layout.size.height.toFloat() / layout.lineCount / composeTestRule.density.density
        assertEquals("field line height", BODY_LARGE_LINE_DP, lineHeightDp, FIT_SLACK_DP)
    }

    /** Every field row stays in the pane and its insert call keeps clear of the label. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFieldListFitsAtBothTextScales() {
        /** The default editor state with the Track rows fields. */
        val state = TemplateEditorState.initial(emptyList())
        assertTrue("the default editor has fields", state.fields.size >= 7)
        /** The mutable content the case renders once. */
        val first = arms().first()
        val scene = showScene(state, first.first, first.second)
        for ((width, scale) in arms()) {
            /** The arm named in each failure message. */
            val context = "width $width dp, scale $scale"
            scene.state.value = state
            scene.width.value = width
            scene.scale.value = scale
            composeTestRule.waitForIdle()
            for ((index, field) in state.fields.withIndex()) {
                /** Bounds of the row that holds the field label. */
                val row: DpRect = composeTestRule
                    .onAllNodes(hasTestTag("field-row"), useUnmergedTree = true)[index]
                    .getUnclippedBoundsInRoot()
                /** Bounds of the field label's own text. */
                val label: DpRect = boundsOf(
                    hasText(field.label).and(hasAnyAncestor(hasTestTag("field-row"))),
                )
                /** Bounds of the insert call the row draws at its end. */
                val insert: DpRect = composeTestRule
                    .onAllNodesWithTag("insert-text", useUnmergedTree = true)[index]
                    .getUnclippedBoundsInRoot()
                assertInsidePane(row, width, "the row of ${field.label}", context)
                assertInsidePane(label, width, "the label ${field.label}", context)
                assertInsidePane(insert, width, "the insert call ${field.insert}", context)
                assertTrue(
                    "the label ${field.label} ends at ${label.right.value} before the insert call at ${insert.left.value} " +
                        "or the call wraps below it ($context)",
                    label.right.value <= insert.left.value + FIT_SLACK_DP ||
                        insert.top.value >= label.bottom.value - FIT_SLACK_DP,
                )
            }
        }
    }
}
