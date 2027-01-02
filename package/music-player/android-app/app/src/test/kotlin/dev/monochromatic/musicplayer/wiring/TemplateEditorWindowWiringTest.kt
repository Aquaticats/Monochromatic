// Wiring cases of the template editor inside the generated whole window: the Settings list opens the narrow page
// with its Back target and template field, and on a wide window the list chooses which template the right pane edits
// without losing either template's draft.

// What:     `package dev.monochromatic.musicplayer.wiring` groups the Robolectric Compose tests beside the shared fixtures.
// Why:      The cases render the real player host and read the texts and controls a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` names the application context that holds the saved templates.
// Why:      Each case starts from the default template texts, written through the store.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.compose.ui.semantics` reads the editable text and heading semantics a listener meets.
// Why:      The field's drawn text is checked through the semantics tree, not a state object behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties, getOrNull } from "@compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull

// What:     `import androidx.compose.ui.test` drives the real renderer through clicks, text input and semantics.
// Why:      Every case acts as a listener does and reads the drawn result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasClickAction, hasSetTextAction, hasText, ... } from "@compose/ui/test";
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.requestFocus

// What:     `import androidx.test.core.app.ApplicationProvider` gives the app context whose preferences hold templates.
// Why:      Each case starts from a known stored template.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer` names the real host, controller and theme.
// Why:      The cases render the app's real route stack rather than a stand-in page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SessionStore, SweepProgress, playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `import org.junit` registers the cases, assertions and the reset hook.
// Why:      The Android Compose rule renders the real screen and the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Assert, Before, Rule, Test, RunWith } from "junit";
// ```
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Spoken name of the Back target on the narrow template page. */
private const val EDITOR_BACK_NAME: String = "Back to Settings"

/** A valid template text stored into one template to tell both templates' drafts apart. */
private const val EDITED_TEMPLATE: String = "\$mi(title)\$"

// What:     `fun templateRow(label)` matches the Settings row of one template as either frame gives it to a listener.
// Why:      The hand-written list gives the row its label as text; the generated window gives the row one spoken name,
//           the label and its line together, so both frames are found by the name a listener hears.
//
// In TS you'd write (pseudocode):
// ```ts
// const templateRow = (label) => hasText(label).and(clickable).or(hasDescriptionStartsWith(label + ", ").and(clickable));
// ```
/** Matches the clickable Settings row of the template named [label], in either frame. */
private fun templateRow(label: String): SemanticsMatcher =
    (hasText(label) and hasClickAction()) or
        (hasContentDescription(label + ", ", substring = true) and hasClickAction())

// What:     `fun selectedTemplateRow(label)` matches that row while it is the wide list's choice.
// Why:      The hand-written list marks the choice with the selected property; the generated window says
//           "Current page" in the row's description, so both marks are read as the same choice.
//
// In TS you'd write (pseudocode):
// ```ts
// const selectedTemplateRow = (label) => templateRow(label).and(isSelected.or(hasDescription("Current page")));
// ```
/** Matches the chosen template row named [label], in either frame. */
private fun selectedTemplateRow(label: String): SemanticsMatcher =
    templateRow(label) and (isSelected() or hasContentDescription("Current page"))

// What:     `fun unselectedTemplateRow(label)` matches that row while another template is the choice.
// Why:      The hand-written list marks the choice with the selected property; the generated window says
//           "Current page" in the row's description instead, so neither mark means the other template is chosen.
//
// In TS you'd write (pseudocode):
// ```ts
// const unselectedTemplateRow = (label) => templateRow(label).and(node => node.selected !== true && !node.description?.includes("Current page"));
// ```
/** Matches a template row named [label] that is not the wide list's choice, in either frame. */
private fun unselectedTemplateRow(label: String): SemanticsMatcher =
    templateRow(label) and SemanticsMatcher("not the chosen template") { node ->
        node.config.getOrNull(SemanticsProperties.Selected) != true &&
            node.config.getOrNull(SemanticsProperties.ContentDescription)?.any { line -> line.contains("Current page") } != true
    }

// What:     `class TemplateEditorWindowWiringTest` renders the real host at a narrow and a wide window.
// Why:      The template page and the wide Settings list stand in the generated window when its switch is on and in
//           the hand-written pages when it is off; the listener must meet the same behaviour both ways.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("template editor in the template window", () => { /* cases rendered with a test renderer */ });
// ```
/** Renders the real host and drives the template editor through what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TemplateEditorWindowWiringTest {
    /** Compose test rule hosting each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose preference file holds the templates. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a reporting stand-in engine, so no native audio library is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Starts each case with the Track rows template at its default and an idle sweep. */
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

    /** Shows the real host and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Returns the one editable template field as TalkBack finds it. */
    private fun fieldNode(): SemanticsNodeInteraction = composeTestRule.onNode(hasSetTextAction())

    /** Returns the text the template field currently holds. */
    private fun fieldText(): String {
        /** Semantics node of the editable field. */
        val node = fieldNode().fetchSemanticsNode()
        return node.config.getOrNull(SemanticsProperties.EditableText)?.text
            ?: node.config.getOrNull(SemanticsProperties.Text)?.joinToString("") { part -> part.text }
            ?: error("the template field exposes no text")
    }

    /** Prints the field's semantics and layout at one step of a case. */
    private fun probeStep(label: String) {
        /** Semantics node of the editable field. */
        val node = fieldNode().fetchSemanticsNode()
        /** Layout the field hands out now. */
        val layouts = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
        node.config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)?.action?.invoke(layouts)
        /** The same field when the unmerged tree is read. */
        val raw = composeTestRule.onNodeWithTag("field-input", useUnmergedTree = true).fetchSemanticsNode()
        println(
            "PROBE[$label] editable=${node.config.getOrNull(SemanticsProperties.EditableText)?.text} " +
                "rawEditable=${raw.config.getOrNull(SemanticsProperties.EditableText)?.text} " +
                "selection=${node.config.getOrNull(SemanticsProperties.TextSelectionRange)} " +
                "focused=${node.config.getOrNull(SemanticsProperties.Focused)} " +
                "layout=${layouts.firstOrNull()?.layoutInput?.text?.text}",
        )
    }

    /** The narrow Settings list opens the template page and its Back target returns to Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNarrowSettingsListOpensTheTemplatePageAndBackReturns() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNode(templateRow("Track rows")).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).assertExists()
        composeTestRule.onNode(
            hasText("Track rows") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        fieldNode().assertExists()
        assertEquals("the page opens on the chosen template", TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(templateRow("Track rows")).assertExists()
        composeTestRule.onAllNodes(hasSetTextAction()).assertCountEquals(0)
    }

    /** On a wide window the list marks the chosen template and the right pane edits that template. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theWideSettingsListChoosesTheTemplateItsPaneEdits() {
        showHost()
        composeTestRule.openSettings()
        fieldNode().assertExists()
        assertEquals("the pane opens on Track rows", TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNode(selectedTemplateRow("Track rows")).assertExists()
        composeTestRule.onNode(unselectedTemplateRow("Playing track")).assertExists()
        probeStep("start")
        composeTestRule.onNode(templateRow("Playing track")).performClick()
        composeTestRule.waitForIdle()
        probeStep("after choosing Playing track")
        composeTestRule.onNode(selectedTemplateRow("Playing track")).assertExists()
        assertEquals("the pane edits Playing track", TemplateKind.PLAYING_TRACK.defaultTemplate, fieldText())
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        probeStep("after focus request")
        fieldNode().performTextReplacement(EDITED_TEMPLATE)
        composeTestRule.waitForIdle()
        probeStep("after typing")
        assertEquals("the typed text is drawn", EDITED_TEMPLATE, fieldText())
        composeTestRule.onNode(templateRow("Track rows")).performClick()
        composeTestRule.waitForIdle()
        probeStep("after choosing Track rows")
        assertEquals("Track rows keeps its own text", TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNode(templateRow("Playing track")).performClick()
        composeTestRule.waitForIdle()
        probeStep("after Playing track chosen again")
        composeTestRule.onNode(selectedTemplateRow("Playing track")).assertExists()
        /** Full semantics config of the field node at the final check. */
        val finalNode = fieldNode().fetchSemanticsNode()
        /** The layout the field hands out at the final check. */
        val finalLayouts = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
        finalNode.config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)?.action?.invoke(finalLayouts)
        /** The text of that layout, which is what is drawn. */
        val finalLayoutText = finalLayouts.firstOrNull()?.layoutInput?.text?.text
        /** The field node when the unmerged tree is read. */
        val unmergedNode = composeTestRule.onNode(hasSetTextAction(), useUnmergedTree = true).fetchSemanticsNode()
        /** The text that unmerged node holds. */
        val unmergedText = unmergedNode.config.getOrNull(SemanticsProperties.EditableText)?.text
        /** The field text before sending pending snapshot notifications. */
        val beforeNotify = fieldText()
        composeTestRule.runOnIdle { androidx.compose.runtime.snapshots.Snapshot.sendApplyNotifications() }
        composeTestRule.waitForIdle()
        /** The field text after sending pending snapshot notifications. */
        val afterNotify = fieldText()
        assertEquals("PROBE before=$beforeNotify after=$afterNotify editable=${fieldText()} unmerged=$unmergedText layout=$finalLayoutText nodes=${composeTestRule.onAllNodes(hasSetTextAction()).fetchSemanticsNodes().size}", EDITED_TEMPLATE, afterNotify)
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        probeStep("after refocus")
    }
}
