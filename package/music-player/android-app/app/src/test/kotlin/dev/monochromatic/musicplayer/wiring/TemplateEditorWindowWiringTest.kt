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
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isNotSelected
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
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

    /** The narrow Settings list opens the template page and its Back target returns to Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNarrowSettingsListOpensTheTemplatePageAndBackReturns() {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.onNode(hasText("Track rows") and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).assertExists()
        composeTestRule.onNode(
            hasText("Track rows") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        fieldNode().assertExists()
        assertEquals("the page opens on the chosen template", TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("Track rows") and hasClickAction()).assertExists()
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
        composeTestRule.onNode(hasText("Track rows") and isSelected() and hasClickAction()).assertExists()
        composeTestRule.onNode(hasText("Playing track", substring = true) and isNotSelected() and hasClickAction())
            .assertExists()
        composeTestRule.onNode(hasText("Playing track", substring = true) and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("Playing track", substring = true) and isSelected() and hasClickAction())
            .assertExists()
        assertEquals("the pane edits Playing track", TemplateKind.PLAYING_TRACK.defaultTemplate, fieldText())
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        fieldNode().performTextReplacement(EDITED_TEMPLATE)
        composeTestRule.waitForIdle()
        assertEquals("the typed text is drawn", EDITED_TEMPLATE, fieldText())
        composeTestRule.onNode(hasText("Track rows") and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        assertEquals("Track rows keeps its own text", TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNode(hasText("Playing track", substring = true) and hasClickAction()).performClick()
        composeTestRule.waitForIdle()
        assertEquals("Playing track keeps its draft", EDITED_TEMPLATE, fieldText())
    }
}
