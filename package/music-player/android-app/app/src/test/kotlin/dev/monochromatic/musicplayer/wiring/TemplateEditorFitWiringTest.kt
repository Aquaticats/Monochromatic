// Wiring cases of the template editor's fit at the two text scales and at a narrow and a wide window, rendered for
// real under Robolectric in the generated window: a long template, a long mistake sentence and the help line wrap
// inside the pane, stay above the Fields heading, and every field row keeps its label clear of its insert call.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host and read the drawn template editor.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android's context holds the saved templates the host reads.
// Why:      Each case saves the template text the editor opens on.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     Compose's runtime and density locals supply the test text scale to the host.
// Why:      The editor draws at the system text scale, changed by the 200 percent arms.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, MutableState, mutableStateOf } from "compose/runtime";
// import { LocalDensity } from "compose/ui/platform";
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull

// What:     Compose's test matchers, actions and bounds find the editor controls and read their drawn boxes.
// Why:      The cases act as a listener does and measure what the real window draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasAnyAncestor, hasClickAction, hasContentDescription, hasSetTextAction, hasTestTag, hasText,
//          performClick, performScrollTo, performTextInputSelection, requestFocus } from "compose/ui/test";
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect

// What:     The app imports name the host, fake engine, stored templates and the editor model.
// Why:      The cases render the real host and read its template editor page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SessionStore, SweepProgress,
//          playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     JUnit imports register the rule, assertions, reset hook and the Robolectric configuration.
// Why:      Each case runs the real Compose host on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Before, Assert, Rule, Test, RunWith, Config } from "junit";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val NARROW_QUALIFIER` gives a phone-width window at one pixel per dp.
// Why:      The narrow arms test the editor page at the 360 dp phone width.
//
// In TS you'd write (pseudocode):
// ```ts
// const NARROW_QUALIFIER = "w360dp-h1200dp-mdpi";
// ```
/** Device qualifiers of the narrow phone window: 360 dp wide at one pixel per dp. */
private const val NARROW_QUALIFIER = "w360dp-h1200dp-mdpi"

// What:     `private const val PHONE_QUALIFIER` gives the 411 dp phone window of the three-line cases.
// Why:      Those cases pin the phone width where the template takes three lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const PHONE_QUALIFIER = "w411dp-h1200dp-mdpi";
// ```
/** Device qualifiers of the 411 dp phone window at one pixel per dp. */
private const val PHONE_QUALIFIER = "w411dp-h1200dp-mdpi"

// What:     `private const val WIDE_QUALIFIER` gives a window whose right Settings pane is 851 dp wide.
// Why:      At the stock list ratio the editor pane takes the rest of the 1337 dp window.
//
// In TS you'd write (pseudocode):
// ```ts
// const WIDE_QUALIFIER = "w1337dp-h1200dp-mdpi";
// ```
/** Device qualifiers of the wide window whose editor pane is the unfolded inner display's width. */
private const val WIDE_QUALIFIER = "w1337dp-h1200dp-mdpi"

/** Width in dp of the narrow phone window. */
private const val NARROW_PANE_WIDTH_DP: Float = 360f

/** Width in dp of the unfolded inner display's editor pane. */
private const val WIDE_PANE_WIDTH_DP: Float = 851f

/** Width in dp of the wide window, whose list pane leaves 851 dp for the editor. */
private const val WIDE_WINDOW_WIDTH_DP: Float = 1337f

/** Left edge in dp of the editor pane in the wide window. */
private const val WIDE_PANE_LEFT_DP: Float = WIDE_WINDOW_WIDTH_DP - WIDE_PANE_WIDTH_DP

/** Width in dp of the phone window used by the three-line cases. */
private const val PHONE_PANE_WIDTH_DP: Float = 411f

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

/** Line height in dp of a body-large line at ordinary text scale, Android's Material role. */
private const val BODY_LARGE_LINE_DP: Float = 24f

// What:     `class TemplateEditorFitWiringTest` groups the cases of the editor's wrapped text at both text scales.
// Why:      D143 makes the editor draw in the app's normal text font; the layout must still hold at 100 and 200
//           percent text in a narrow and a wide window.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("template editor fit", () => { /* cases rendered in the real host */ });
// ```
/** Renders the template editor in the real host at a chosen window width and text scale and reads its text boxes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = NARROW_QUALIFIER)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TemplateEditorFitWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose stored templates the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts each case with the default templates and an idle sweep. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.TRACK_ROWS,
            text = TemplateKind.TRACK_ROWS.defaultTemplate,
        )
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.PLAYING_TRACK,
            text = TemplateKind.PLAYING_TRACK.defaultTemplate,
        )
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Shows the real host on [templateText] at [fontScale], opens the Track rows editor and returns its state tester. */
    private fun showEditor(
        templateText: String,
        fontScale: MutableState<Float>,
    ): StateRestorationTester {
        SessionStore.saveTemplate(context = context, kind = TemplateKind.TRACK_ROWS, text = templateText)
        /** Tester that can save and restore the state like a turn of the device. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(inherited.density, fontScale.value)) {
                playerTheme {
                    playerHost(
                        controller = PlayerController(ReportingAudioEngine()),
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
        composeTestRule.onNode(
            hasContentDescription("Track rows", substring = true) and hasClickAction(),
            useUnmergedTree = true,
        ).performScrollTo().performClick()
        composeTestRule.waitForIdle()
        return restoration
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

    /** Asserts [bounds] lies inside the pane that starts at [paneLeftDp] and is [widthDp] wide. */
    private fun assertInsidePane(
        bounds: DpRect,
        paneLeftDp: Float,
        widthDp: Float,
        label: String,
        context: String,
    ) {
        assertTrue("$label starts at ${bounds.left.value}, before the pane ($context)",
            bounds.left.value >= paneLeftDp - FIT_SLACK_DP)
        assertTrue("$label ends at ${bounds.right.value}, past the pane width $widthDp ($context)",
            bounds.right.value <= paneLeftDp + widthDp + FIT_SLACK_DP)
    }

    /** Editor state holding one template text, with the caret at [caret]. */
    private fun stateWith(text: String, caret: Int, focused: Boolean = false): TemplateEditorState =
        TemplateEditorState.initial(emptyList())
            .withEdit(TemplateEditorEdit(text = text, selectionStart = caret, selectionEnd = caret))
            .withFocus(focused)

    /** Focuses the template field and puts the caret at [offset]. */
    private fun placeCaret(offset: Int) {
        composeTestRule.onNode(hasSetTextAction()).requestFocus()
        composeTestRule.onNode(hasSetTextAction()).performTextInputSelection(TextRange(offset))
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
    }

    /** Text scales every fit case runs at a fixed width. */
    private fun scales(): List<Float> = listOf(ORDINARY_TEXT_SCALE, LARGE_TEXT_SCALE)

    /** A long template grows the field, wraps inside the pane and stays above the Fields heading. */
    private fun assertLongTemplateFits(paneLeftDp: Float, paneWidthDp: Float) {
        /** Text scale changed by the two arms. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = LONG_TEMPLATE, fontScale = scale)
        for (nextScale in scales()) {
            /** The arm named in each failure message. */
            val context = "width $paneWidthDp dp, scale $nextScale"
            scale.value = nextScale
            composeTestRule.waitForIdle()
            /** Bounds of the text field that holds the template. */
            val field = boundsOf(hasSetTextAction())
            assertInsidePane(field, paneLeftDp, paneWidthDp, "the template field", context)
            assertTrue("a long template grows the field past one line ($context): ${field.bottom.value - field.top.value} dp",
                field.bottom.value - field.top.value > 56f * nextScale)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            assertTrue("the Fields heading at ${heading.top.value} stays below the field ending at ${field.bottom.value} ($context)",
                heading.top.value >= field.bottom.value - FIT_SLACK_DP)
        }
    }

    /** A long template fits on the narrow phone page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongTemplateFitsAtBothTextScalesOnANarrowWindow() {
        assertLongTemplateFits(paneLeftDp = 0f, paneWidthDp = NARROW_PANE_WIDTH_DP)
    }

    /** A long template fits in the wide editor pane beside the Settings list. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun aLongTemplateFitsAtBothTextScalesBesideTheSettingsList() {
        assertLongTemplateFits(paneLeftDp = WIDE_PANE_LEFT_DP, paneWidthDp = WIDE_PANE_WIDTH_DP)
    }

    /** A long mistake sentence wraps inside the pane and stays above the Fields heading. */
    private fun assertMistakeLineFits(paneLeftDp: Float, paneWidthDp: Float) {
        /** The invalid template state whose mistake sentence wraps. */
        val state = stateWith(LONG_MISTAKE_TEMPLATE, LONG_MISTAKE_TEMPLATE.length)
        assertTrue("the unknown field makes a mistake line", state.mistakeLines.isNotEmpty())
        /** Text scale changed by the two arms. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = TemplateKind.TRACK_ROWS.defaultTemplate, fontScale = scale)
        composeTestRule.onNode(hasSetTextAction()).requestFocus()
        composeTestRule.onNode(hasSetTextAction()).performTextReplacement(LONG_MISTAKE_TEMPLATE)
        composeTestRule.waitForIdle()
        for (nextScale in scales()) {
            /** The arm named in each failure message. */
            val context = "width $paneWidthDp dp, scale $nextScale"
            scale.value = nextScale
            composeTestRule.waitForIdle()
            /** Bounds of the mistake sentence. */
            val mistake = boundsOf(hasText("has no field called", substring = true))
            assertInsidePane(mistake, paneLeftDp, paneWidthDp, "the mistake sentence", context)
            assertTrue("the long mistake sentence wraps ($context): ${mistake.bottom.value - mistake.top.value} dp",
                mistake.bottom.value - mistake.top.value > 16f * nextScale)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            assertTrue("the Fields heading stays below the mistake ending at ${mistake.bottom.value} ($context)",
                heading.top.value >= mistake.bottom.value - FIT_SLACK_DP)
        }
    }

    /** A long mistake sentence fits on the narrow phone page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMistakeLineFitsAtBothTextScalesOnANarrowWindow() {
        assertMistakeLineFits(paneLeftDp = 0f, paneWidthDp = NARROW_PANE_WIDTH_DP)
    }

    /** A long mistake sentence fits in the wide editor pane beside the Settings list. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun aMistakeLineFitsAtBothTextScalesBesideTheSettingsList() {
        assertMistakeLineFits(paneLeftDp = WIDE_PANE_LEFT_DP, paneWidthDp = WIDE_PANE_WIDTH_DP)
    }

    /** The help signature and sentence stay inside the pane, wrapped, above the Fields heading. */
    private fun assertHelpLineFits(paneLeftDp: Float, paneWidthDp: Float) {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        /** The help the editor shows for that caret. */
        val help = state.help ?: error("the caret inside tf( shows help")
        /** Text scale changed by the two arms. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        /** Tester that restores the focused field with its caret in the call, so help stands on the first frame. */
        val restoration = showEditor(templateText = HELP_TEMPLATE, fontScale = scale)
        placeCaret(HELP_CARET)
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        for (nextScale in scales()) {
            /** The arm named in each failure message. */
            val context = "width $paneWidthDp dp, scale $nextScale"
            scale.value = nextScale
            placeCaret(HELP_CARET)
            /** Bounds of the signature line. */
            val signature = boundsOf(hasContentDescription(help.signature))
            assertInsidePane(signature, paneLeftDp, paneWidthDp, "the help signature", context)
            /** Bounds of the argument sentence under it. */
            val description = boundsOf(hasText(help.description))
            assertInsidePane(description, paneLeftDp, paneWidthDp, "the help sentence", context)
            assertTrue("the help sentence has a line ($context): ${description.bottom.value - description.top.value} dp",
                description.bottom.value - description.top.value >= 16f * nextScale - FIT_SLACK_DP)
            assertTrue("the sentence sits under the signature ($context)",
                description.top.value >= signature.bottom.value - FIT_SLACK_DP)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            /** Bounds of the reserved area under the field. */
            val supportArea = boundsOf(hasTestTag("support-area"))
            /** Bounds of the help block inside the reserved area. */
            val helpBlock = boundsOf(hasTestTag("help-block"))
            assertTrue("the Fields heading at ${heading.top.value} stays below the help ending at ${description.bottom.value} (signature $signature, support area $supportArea, help block $helpBlock) ($context)",
                heading.top.value >= description.bottom.value - FIT_SLACK_DP)
        }
    }

    /** The help line fits on the narrow phone page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpLineFitsAtBothTextScalesOnANarrowWindow() {
        assertHelpLineFits(paneLeftDp = 0f, paneWidthDp = NARROW_PANE_WIDTH_DP)
    }

    /** A help line that appears after the page opens moves the Fields heading down with it. */
    private fun assertHelpAppearingAfterOpenMovesTheHeading(paneLeftDp: Float, paneWidthDp: Float) {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        /** The help the editor shows for that caret. */
        val help = state.help ?: error("the caret inside tf( shows help")
        /** Text scale changed by the two arms. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = HELP_TEMPLATE, fontScale = scale)
        placeCaret(HELP_CARET)
        for (nextScale in scales()) {
            /** The arm named in each failure message. */
            val context = "width $paneWidthDp dp, scale $nextScale"
            scale.value = nextScale
            composeTestRule.waitForIdle()
            placeCaret(HELP_CARET)
            /** Bounds of the argument sentence under the signature. */
            val description = boundsOf(hasText(help.description))
            assertInsidePane(description, paneLeftDp, paneWidthDp, "the help sentence", context)
            /** Bounds of the Fields heading that follows the field. */
            val heading = boundsOf(hasText("Fields"))
            /** Bounds of the reserved area under the field. */
            val supportArea = boundsOf(hasTestTag("support-area"))
            /** Bounds of the help block inside the reserved area. */
            val helpBlock = boundsOf(hasTestTag("help-block"))
            assertTrue("the Fields heading at ${heading.top.value} stays below the help ending at ${description.bottom.value} " +
                "(support area $supportArea, help block $helpBlock) ($context)",
                heading.top.value >= description.bottom.value - FIT_SLACK_DP)
        }
    }

    /** The help line that appears after the page opens moves the Fields heading with it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpAppearingAfterOpenMovesTheHeadingAtBothTextScalesOnANarrowWindow() {
        assertHelpAppearingAfterOpenMovesTheHeading(paneLeftDp = 0f, paneWidthDp = NARROW_PANE_WIDTH_DP)
    }

    /** The help line fits in the wide editor pane beside the Settings list. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun theHelpLineFitsAtBothTextScalesBesideTheSettingsList() {
        assertHelpLineFits(paneLeftDp = WIDE_PANE_LEFT_DP, paneWidthDp = WIDE_PANE_WIDTH_DP)
    }

    /** A three-line template keeps all three lines inside the field box. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = PHONE_QUALIFIER)
    fun aThreeLineTemplateFitsInsideTheFieldBox() {
        /** Text scale shown by this case. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = THREE_LINE_TEMPLATE, fontScale = scale)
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

    /** The label in the outline ends above the text, at ordinary and at large text. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = PHONE_QUALIFIER)
    fun theLabelInTheOutlineStaysClearOfTheText() {
        /** Text scale shown by this case. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = TemplateKind.TRACK_ROWS.defaultTemplate, fontScale = scale)
        for (shown in scales()) {
            composeTestRule.runOnIdle { scale.value = shown }
            composeTestRule.waitForIdle()
            /** Bounds of the word "Template" on the outline. */
            val label = boundsOf(hasTestTag("template-label"))
            /** Bounds of the text field inside the outline. */
            val field = composeTestRule.onNode(hasSetTextAction()).getUnclippedBoundsInRoot()
            assertTrue(
                "at text scale $shown the label ends at ${label.bottom} and the text begins at ${field.top}",
                label.bottom.value <= field.top.value + FIT_SLACK_DP,
            )
        }
    }

    /** The help sentence lines use Android's body-small line height, not the font's natural one. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = PHONE_QUALIFIER)
    fun theHelpSentenceKeepsItsBodySmallLineHeight() {
        /** The focused state whose caret sits inside tf(. */
        val state = stateWith(HELP_TEMPLATE, HELP_CARET, focused = true)
        /** Text scale shown by this case. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = HELP_TEMPLATE, fontScale = scale)
        placeCaret(HELP_CARET)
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
    @Config(qualifiers = PHONE_QUALIFIER)
    fun theTemplateFieldKeepsItsBodyLargeLineHeight() {
        /** Text scale shown by this case. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = THREE_LINE_TEMPLATE, fontScale = scale)
        /** Drawn text layout of the template field. */
        val layout = layoutOf(composeTestRule.onNode(hasSetTextAction()).fetchSemanticsNode())
        assertEquals("the template takes three lines", 3, layout.lineCount)
        /** One line's drawn height in dp. */
        val lineHeightDp = layout.size.height.toFloat() / layout.lineCount / composeTestRule.density.density
        assertEquals("field line height", BODY_LARGE_LINE_DP, lineHeightDp, FIT_SLACK_DP)
    }

    /** Every field row stays in the pane and its insert call keeps clear of the label. */
    private fun assertFieldListFits(paneLeftDp: Float, paneWidthDp: Float) {
        /** The default editor state with the Track rows fields. */
        val state = TemplateEditorState.initial(emptyList())
        assertTrue("the default editor has fields", state.fields.size >= 7)
        /** Text scale changed by the two arms. */
        val scale = mutableStateOf(ORDINARY_TEXT_SCALE)
        showEditor(templateText = TemplateKind.TRACK_ROWS.defaultTemplate, fontScale = scale)
        for (nextScale in scales()) {
            /** The arm named in each failure message. */
            val context = "width $paneWidthDp dp, scale $nextScale"
            scale.value = nextScale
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
                assertInsidePane(row, paneLeftDp, paneWidthDp, "the row of ${field.label}", context)
                assertInsidePane(label, paneLeftDp, paneWidthDp, "the label ${field.label}", context)
                assertInsidePane(insert, paneLeftDp, paneWidthDp, "the insert call ${field.insert}", context)
                assertTrue(
                    "the label ${field.label} ends at ${label.right.value} before the insert call at ${insert.left.value} " +
                        "or the call wraps below it ($context)",
                    label.right.value <= insert.left.value + FIT_SLACK_DP ||
                        insert.top.value >= label.bottom.value - FIT_SLACK_DP,
                )
            }
        }
    }

    /** The field list fits on the narrow phone page. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFieldListFitsAtBothTextScalesOnANarrowWindow() {
        assertFieldListFits(paneLeftDp = 0f, paneWidthDp = NARROW_PANE_WIDTH_DP)
    }

    /** The field list fits in the wide editor pane beside the Settings list. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = WIDE_QUALIFIER)
    fun theFieldListFitsAtBothTextScalesBesideTheSettingsList() {
        assertFieldListFits(paneLeftDp = WIDE_PANE_LEFT_DP, paneWidthDp = WIDE_PANE_WIDTH_DP)
    }
}
