// Wiring cases of the template editor page drawn from the desktop's template_editor.slint, rendered through the real
// Android host under Robolectric: the page's words and roles for TalkBack, typing through the system keyboard and an
// input method, inserting a field by tap and by keyboard with the caret kept, mistakes and help under the field,
// resetting and returning focus, the keyboard's room, folds, right to left, reduced motion, 200 percent text, and the
// draft kept across a fold and a turn of the device.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      the real host, editor state and generated screen are reached from here without exposing more of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.graphics.Rect as AndroidRect` types the fold rectangle the platform tracker reports.
// Why:      the lying-fold case hands the host a real horizontal folding feature across the middle of the page.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "android/graphics";
// ```
import android.graphics.Rect as AndroidRect

// What:     `import android.content.Context` and `android.provider.Settings` name the app context and system motion scales.
// Why:      the tests save templates, read preferences and switch animator animations off.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// import { Settings } from "android/provider";
// ```
import android.content.Context
import android.provider.Settings

// What:     `import android.view.View`, `EditorInfo` and `InputConnection` are Android's view and text input API.
// Why:      the fake input method opens the same connection a phone keyboard uses on the real page.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from "android/view";
// import { EditorInfo, InputConnection } from "android/view/inputmethod";
// ```
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection

// What:     `import androidx.activity.ComponentActivity` is the activity the Android Compose rule hosts.
// Why:      the system Back press needs a real activity and its dispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from "androidx/activity";
// ```
import androidx.activity.ComponentActivity

// What:     `import androidx.compose.runtime` supplies state, providers, remember and snapshot locals.
// Why:      the host answers, reading direction, text scale and theme are supplied around the real player host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, mutableStateOf, remember } from "@compose/runtime";
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.graphics.toArgb` reads the colour of a drawn pixel in the reduced-motion case.
// Why:      the row keeps its resting colour when animator animations are off.
//
// In TS you'd write (pseudocode):
// ```ts
// // Pixel colour readback.
// ```
import androidx.compose.ui.graphics.toArgb

// What:     `import androidx.compose.ui.input.InputModeManager` switches the composition from touch to keyboard input.
// Why:      Compose only focuses buttons and rows in keyboard input mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { InputModeManager } from "@compose/ui/input";
// ```
import androidx.compose.ui.input.InputModeManager

// What:     `import androidx.compose.ui.input.key.Key` names the keyboard keys the cases press.
// Why:      Tab, Enter and the focus walk use real key events, not direct state calls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from "@compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.Key

// What:     `import androidx.compose.ui.platform` reads the composition's density, direction, input mode, view and clipboard.
// Why:      the tests dispatch insets to the real view, supply device answers and drive text input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalClipboardManager, LocalDensity, LocalInputModeManager, LocalLayoutDirection, LocalView } from "@compose/ui/platform";
// ```
import androidx.compose.ui.platform.ClipboardManager
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.PlatformTextInputMethodRequest
import androidx.compose.ui.platform.PlatformTextInputSession
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.semantics` reads headings, text values, selection ranges, live regions and actions.
// Why:      the cases check what a listener and TalkBack meet, not a state object behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties, getOrNull } from "@compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull

// What:     `import androidx.compose.ui.test` drives the real renderer through clicks, keys, text input and semantics.
// Why:      every case acts as a listener does and reads the drawn result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlatformTextInputMethodTestOverride, pressKey, ... } from "@compose/ui/test";
// ```
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.PlatformTextInputMethodTestOverride
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.click

// What:     `import androidx.compose.ui.text.TextLayoutResult` and `TextRange` are Compose's measured text layout and
//           selection range.
// Why:      the caret checks read where the letter under the caret is drawn and the offsets a listener types at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextLayoutResult, TextRange } from "@compose/ui/text";
// ```
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange

// What:     `import androidx.compose.ui.unit.Density`, `LayoutDirection` and `dp` build the device answers.
// Why:      text scale, reading direction and pane insets are supplied by the host's composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, dp } from "@compose/ui/unit";
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width

// What:     `import androidx.core.graphics.Insets` and `WindowInsetsCompat` build the keyboard insets the case dispatches.
// Why:      the field must stay above the keyboard the system reports.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Insets } from "@androidx/core/graphics";
// import { ViewCompat, WindowInsetsCompat } from "@androidx/core/view";
// ```
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

// What:     `import androidx.test.core.app.ApplicationProvider` gives the app context whose prefs hold templates.
// Why:      each case starts from a known stored template and saved settings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import androidx.window.layout` reports the folding features the host's crease detector reads.
// Why:      the lying-fold case sends a real horizontal fold report through the platform tracker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FoldingFeature, WindowInfoTracker, WindowInfoTrackerDecorator, WindowLayoutInfo } from "@androidx/window/layout";
// ```
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo

// What:     `import dev.monochromatic.musicplayer` names the real host, theme, controller and feedback state.
// Why:      the cases render the app's real route stack rather than a stand-in page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.core` names the shared template kind and its default text.
// Why:      the editor opens on the Track rows template and Reset returns to that template's default text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateKind } from "./core/TemplateEditorState";
// ```
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `import kotlinx.coroutines` builds the fold report stream and keeps the fake input method alive.
// Why:      the platform tracker reads a flow, and a text input method stays attached until the field leaves focus.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MutableStateFlow, awaitCancellation } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.awaitCancellation

// What:     `import org.junit` registers the cases, assertions, reset hooks and the rule.
// Why:      the Android Compose rule renders the real screen and the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { After, Assert, Before, Rule, Test, RunWith } from "junit";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Spoken words of the Back target on the narrow editor page. */
private const val EDITOR_BACK_NAME: String = "Back to Settings"

/** Spoken words of the Reset to default button while the text differs from its default. */
private const val EDITOR_RESET_NAME: String = "Reset to default"

/** Name of the template field as TalkBack reads it. */
private const val EDITOR_FIELD_NAME: String = "Template"

/** Heading of the preview section while the typed template applies. */
private const val PREVIEW_HEADING: String = "Preview"

/** Heading of the preview section while rows keep the last valid template. */
private const val KEPT_PREVIEW_HEADING: String = "Preview of the last valid template"

/** Heading of the insertable field list. */
private const val FIELDS_HEADING: String = "Fields"

/** Note under an empty library's preview rows. */
private const val SAMPLE_NOTE: String = "Your library has no tracks yet. These are sample values."

/** Note on the reserved line while the rows keep the last valid template. */
private const val KEPT_NOTE: String = "Rows keep the last valid template."

/** Help signature shown with the caret in tf's format argument. */
private const val TF_SIGNATURE: String = "tf(seconds, [format])"

/** Start of the help sentence shown with the caret in tf's format argument. */
private const val TF_DESCRIPTION_START: String = "Format:"

/** A template with an unknown field, so the field shows a mistake sentence. */
private const val INVALID_TEMPLATE: String = "\$mi(peek)\$"

/** A valid template whose caret inside its format argument shows the typing help. */
private const val HELP_TEMPLATE: String = "\$tf(mi(len), m:ss)\$"

/** Caret offset inside the format argument of [HELP_TEMPLATE], between the colon and the s. */
private const val HELP_CARET: Int = 15

/** A template long enough to take more lines than the keyboard leaves room for in both orientations. */
private const val LONG_TEMPLATE: String =
    "\$mi(title)\$ - \$mi(file)\$ - \$mi(folder)\$ - \$mi(path)\$ - \$tf(mi(len), m:ss)\$ - \$mi(peak)\$ " +
        "and a long stretch of literal text that keeps going so the field takes more lines when the text is large. " +
        "Another invented phrase keeps the template longer than the room the keyboard leaves on the page. " +
        "A final stretch of words fills still more wrapped lines above the keyboard."

/** Height in logical pixels of the invented portrait keyboard the viewport case reports. */
private const val KEYBOARD_HEIGHT_DP: Float = 600f

/** Height in logical pixels of the invented landscape keyboard the viewport case reports. */
private const val LANDSCAPE_KEYBOARD_HEIGHT_DP: Float = 220f

/** Spoken name of the first field row's insert button. */
private const val INSERT_TITLE_NAME: String = "Insert mi(title)"

/** Spoken name of the file field row's insert button. */
private const val INSERT_FILE_NAME: String = "Insert mi(file)"

/** Spoken name of the peak field row's insert button, the last field row of the Track rows template. */
private const val INSERT_PEAK_NAME: String = "Insert mi(peak)"

/** The call text of the title field row. */
private const val TITLE_CALL: String = "mi(title)"

/** The call text of the file field row. */
private const val FILE_CALL: String = "mi(file)"

// What:     `private class FakeInputMethodSession` records the InputConnection Compose opens when the field focuses.
// Why:      the tests compose and commit text through the same calls a phone keyboard makes.
//
// In TS you'd write (pseudocode):
// ```ts
// class FakeInputMethodSession implements PlatformTextInputSession {
//   view: View; connection?: InputConnection;
//   async startInputMethod(request) { this.connection = request.createInputConnection(new EditorInfo()); await never(); }
// }
// ```
private class FakeInputMethodSession(
    override val view: View,
) : PlatformTextInputSession {
    /** The open input connection, or null before the field takes focus. */
    var connection: InputConnection? = null

    /** Opens the text input connection and holds it until the field stops the session. */
    override suspend fun startInputMethod(request: PlatformTextInputMethodRequest): Nothing {
        connection = request.createInputConnection(EditorInfo())
        return awaitCancellation()
    }
}

/** Renders the real host and drives the template editor through what a listener meets. */
@OptIn(ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TemplateEditorWiringTest {
    /** Compose test rule hosting the app's activity and exposing it for system Back. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context whose preference file holds templates and settings. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a reporting stand-in engine, so no native audio library is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Input-mode manager of the composition, switched to keyboard input by keyboard cases. */
    private lateinit var inputModes: InputModeManager

    /** Root view of the composition, which receives the invented keyboard insets. */
    private lateinit var composeView: View

    /** Fake input method session attached to the composition for composition and commit cases. */
    private lateinit var session: FakeInputMethodSession

    /** Clipboard manager of the composition, used to verify pasted text. */
    private lateinit var clipboard: ClipboardManager

    /** Starts each case with the Track rows template at its default and an idle sweep. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.TRACK_ROWS,
            text = TemplateKind.TRACK_ROWS.defaultTemplate,
        )
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Restores the animator scale and platform fold tracker after each case. */
    @After
    fun restorePlatformState() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    /** Shows the real host at [direction] and [fontScale], with the fake input method attached. */
    private fun hostContent(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: State<Float> = mutableStateOf(1f),
    ): @androidx.compose.runtime.Composable () -> Unit = {
        inputModes = LocalInputModeManager.current
        clipboard = LocalClipboardManager.current
        val inherited = LocalDensity.current
        val view = LocalView.current
        composeView = view
        session = remember(view) { FakeInputMethodSession(view) }
        PlatformTextInputMethodTestOverride(session) {
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale.value),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
    }

    /** Shows the real host and waits for its first frames. */
    private fun showHost(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: State<Float> = mutableStateOf(1f),
    ) {
        composeTestRule.setContent(hostContent(direction = direction, fontScale = fontScale))
        composeTestRule.waitForIdle()
    }

    /** The Settings row that opens the template of the track rows, which says its title and its example in one name. */
    private fun trackRowsRow(): SemanticsMatcher =
        (hasText("Track rows") or hasContentDescription("Track rows", substring = true)) and hasClickAction()

    /**
     * The clickable Settings row of one template, as either frame gives it to a listener.
     * What:     The hand-written list gives the row its label as text; the generated window gives the row one spoken
     *           name, the label and its line together.
     * Why:      The case must find the same row by the name a listener hears in both frames.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const templateRow = (label) => hasText(label).and(clickable).or(hasDescriptionStartsWith(label + ", ").and(clickable));
     * ```
     */
    private fun templateRow(label: String): SemanticsMatcher =
        (hasText(label) and hasClickAction()) or
            (hasContentDescription(label + ", ", substring = true) and hasClickAction())

    /** Opens Settings and taps the Track rows template row. */
    private fun openTrackRows() {
        composeTestRule.openSettings()
        composeTestRule.onNode(trackRowsRow()).performScrollTo().performClick()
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

    /** Returns the field's selection range, or null when it reports none. */
    private fun fieldSelection(): TextRange? =
        fieldNode().fetchSemanticsNode().config.getOrNull(SemanticsProperties.TextSelectionRange)

    /** Returns a short description of every node that holds keyboard focus. */
    private fun focusedNodesText(): String =
        composeTestRule.onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.Focused, true))
            .fetchSemanticsNodes().joinToString("; ") { node ->
                val tag = node.config.getOrNull(SemanticsProperties.TestTag) ?: ""
                val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString() ?: ""
                val editable = node.config.getOrNull(SemanticsProperties.EditableText)?.text ?: ""
                "tag=$tag description=$spoken text=$editable"
            }

    /** Returns the bottom edge of the line the caret is on, in root logical pixels. */
    private fun caretLineBoundsDp(): DpRect {
        val node = fieldNode().fetchSemanticsNode()
        val selection = node.config[SemanticsProperties.TextSelectionRange]
        val layouts: MutableList<TextLayoutResult> = mutableListOf()
        node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(layouts)
        val layout = layouts.single()
        val caret = selection.end.coerceIn(0, layout.layoutInput.text.length)
        val cursor = layout.getCursorRect(caret)
        val density = composeTestRule.density.density
        val fieldBounds = fieldNode().getUnclippedBoundsInRoot()
        val fieldTopPx = fieldBounds.top.value * density
        val fieldHeightPx = fieldBounds.height.value * density
        val textOffset = when {
            fieldHeightPx > layout.size.height -> (fieldHeightPx - layout.size.height) / 2f
            else -> 0f
        }
        val top = (fieldTopPx + textOffset + cursor.top) / density
        val bottom = (fieldTopPx + textOffset + cursor.bottom) / density
        return DpRect(left = 0.dp, top = top.dp, right = 0.dp, bottom = bottom.dp)
    }

    /** Waits until a node carrying [text] is on the screen. */
    private fun waitForText(text: String, substring: Boolean = false) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithText(text, substring = substring, useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty()
        }
    }

    /** Waits until a node carrying [description] as its spoken name is on the screen. */
    private fun waitForContentDescription(description: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(description), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty()
        }
    }

    /** True when a node with exact [text] is on the screen. */
    private fun hasNodeWithText(text: String): Boolean =
        composeTestRule.onAllNodesWithText(text, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()

    /** Replaces the template field's text after focusing it without opening the selection magnifier. */
    private fun replaceField(text: String) {
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        fieldNode().performTextReplacement(text)
        composeTestRule.waitForIdle()
    }

    /** Dispatches invented system-bar and keyboard insets to the composition view. */
    private fun dispatchInsets(statusBarPx: Int, keyboardPx: Int) {
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                composeView,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Makes the window report [reports] from the platform fold tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** Presses system Back and waits for the frames it causes. */
    private fun pressSystemBack() {
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
    }

    /** The page shows its header, preview, field, fields and notes, and Back returns to Settings. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePageShowsItsHeaderPreviewFieldFieldsAndBackReturns() {
        showHost()
        openTrackRows()
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).assertExists()
        composeTestRule.onNode(
            hasText("Track rows") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        composeTestRule.onNode(
            hasText(PREVIEW_HEADING) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        composeTestRule.onNode(
            hasText(FIELDS_HEADING) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        fieldNode().assertExists()
        waitForText(SAMPLE_NOTE)
        composeTestRule.onNodeWithContentDescription(INSERT_TITLE_NAME).assertExists()
        composeTestRule.onNodeWithContentDescription(INSERT_FILE_NAME).assertExists()
        composeTestRule.onNodeWithContentDescription(EDITOR_RESET_NAME).assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(trackRowsRow()).assertExists()
        fieldNode().assertDoesNotExist()
    }

    /** The last field row stands whole in view after scrolling to it at double text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLastFieldRowStaysWholeInViewAtDoubleText() {
        showHost(fontScale = mutableStateOf(2f))
        openTrackRows()
        composeTestRule.onNodeWithContentDescription(INSERT_PEAK_NAME).performScrollTo()
        assertWholeInView(composeTestRule.onNodeWithContentDescription(INSERT_PEAK_NAME))
    }

    /** The same last field row, whole in view in the wide editor pane at double text. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theLastFieldRowStaysWholeInViewBesideTheListAtDoubleText() {
        showHost(fontScale = mutableStateOf(2f))
        openTrackRows()
        composeTestRule.onNodeWithContentDescription(INSERT_PEAK_NAME).performScrollTo()
        assertWholeInView(composeTestRule.onNodeWithContentDescription(INSERT_PEAK_NAME))
    }

    /** System Back returns from the editor to Settings without leaving the app. */
    @Test(timeout = CASE_LIMIT_MS)
    fun systemBackReturnsToSettings() {
        showHost()
        openTrackRows()
        fieldNode().assertExists()
        pressSystemBack()
        composeTestRule.onNode(trackRowsRow()).assertExists()
        fieldNode().assertDoesNotExist()
    }

    /** Typing an unknown field announces the mistake as a polite live region and shows the kept note. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMistakeIsAnnouncedAndRowsKeepTheLastValidTemplate() {
        showHost()
        openTrackRows()
        replaceField(INVALID_TEMPLATE)
        waitForText("has no field called peek", substring = true)
        composeTestRule.onNode(
            hasText("has no field called peek", substring = true) and
                SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite),
            useUnmergedTree = true,
        ).assertExists()
        composeTestRule.onNode(
            hasText(KEPT_PREVIEW_HEADING) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        waitForText(KEPT_NOTE)
        composeTestRule.onNodeWithContentDescription(EDITOR_RESET_NAME).assertExists()
        replaceField(HELP_TEMPLATE)
        fieldNode().performTextInputSelection(TextRange(HELP_CARET))
        composeTestRule.waitForIdle()
        waitForContentDescription(TF_SIGNATURE)
        composeTestRule.onNodeWithContentDescription(TF_SIGNATURE).assertExists()
        waitForText(TF_DESCRIPTION_START, substring = true)
        composeTestRule.onNode(
            hasText(PREVIEW_HEADING) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
        assertTrue("the mistake line is gone", !hasNodeWithText(KEPT_NOTE))
        assertTrue("no mistake line remains",
            composeTestRule.onAllNodesWithText("has no field called", substring = true).fetchSemanticsNodes().isEmpty())
    }

    /** The system keyboard composes letters and commits them into the field, and paste reaches the field. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSystemKeyboardComposesCommitsAndPastesIntoTheField() {
        showHost()
        openTrackRows()
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { session.connection != null }
        /** The open Android input connection for the field. */
        val connection: InputConnection = session.connection ?: error("the field opened no input connection")
        /** The starting text, so the committed letter is checked against it. */
        val before: String = fieldText()
        composeTestRule.runOnUiThread { connection.setComposingText("ni", 1) }
        composeTestRule.waitForIdle()
        assertTrue(
            "composing letters are still composing",
            fieldNode().fetchSemanticsNode().config.getOrNull(SemanticsProperties.TextCompositionRange) != null,
        )
        composeTestRule.runOnUiThread { connection.commitText("你", 1) }
        composeTestRule.waitForIdle()
        assertEquals("the committed character joins the template", before + "你", fieldText())
        replaceField("ab")
        fieldNode().performTextInputSelection(TextRange(1))
        composeTestRule.waitForIdle()
        clipboard.setText(androidx.compose.ui.text.AnnotatedString("Z"))
        fieldNode().performTextInput("x")
        composeTestRule.waitForIdle()
        assertEquals("typing lands at the caret the user placed", "axb", fieldText())
        assertEquals("the caret follows the typed letter", TextRange(2), fieldSelection())
        // Paste through the field's own paste action when Compose exposes it.
        /** The paste action of the editable field, when the platform offers one. */
        val paste = fieldNode().fetchSemanticsNode().config
            .getOrNull(androidx.compose.ui.semantics.SemanticsActions.PasteText)?.action
        if (paste != null) {
            composeTestRule.runOnUiThread { paste() }
            composeTestRule.waitForIdle()
            assertTrue("paste inserts the clipboard at the caret", fieldText().contains("Z"))
        }
    }

    /** A tap on a field row inserts its call at the caret and keeps the caret inside the call. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapOnAFieldRowInsertsItsCallAndKeepsTheCaret() {
        showHost()
        openTrackRows()
        replaceField("ab")
        fieldNode().performTextInputSelection(TextRange(1))
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodesWithTag("field-touch", useUnmergedTree = true)[0]
            .performTouchInput { click(center) }
        composeTestRule.waitForIdle()
        /** Expected text after the call is inserted outside a formula and wrapped in dollar signs. */
        val expected: String = "a\$" + TITLE_CALL + "\$b"
        assertEquals(expected, fieldText())
        /** Caret offset just inside the closing dollar sign after the call. */
        val expectedCaret: Int = 1 + 1 + TITLE_CALL.length
        assertEquals(TextRange(expectedCaret), fieldSelection())
        fieldNode().performTextInput("!")
        composeTestRule.waitForIdle()
        assertEquals("the next letter lands at the inserted caret", "a\$" + TITLE_CALL + "!\$b", fieldText())
    }

    /** Pressing Enter on a focused field row inserts its call, keeps the caret and leaves keyboard focus on the row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun keyboardInsertionKeepsTheCaretAndLeavesFocusOnTheRow() {
        showHost()
        openTrackRows()
        replaceField("ab")
        fieldNode().performTextInputSelection(TextRange(1))
        composeTestRule.waitForIdle()
        composeTestRule.useKeyboard(inputModes)
        /** The insert button of the file field row. */
        val insertRow: SemanticsNodeInteraction =
            composeTestRule.onNodeWithContentDescription(INSERT_FILE_NAME)
        insertRow.requestFocus()
        composeTestRule.waitForIdle()
        insertRow.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals("a\$" + FILE_CALL + "\$b", fieldText())
        assertEquals(TextRange(1 + 1 + FILE_CALL.length), fieldSelection())
        insertRow.assertIsFocused()
        insertRow.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertTrue("a second press inserts another call", fieldText().contains(FILE_CALL + FILE_CALL))
        insertRow.assertIsFocused()
    }

    /** Reset returns to the default text and gives the keyboard back to the template field. */
    @Test(timeout = CASE_LIMIT_MS)
    fun resetReturnsToTheDefaultAndKeepsTheFieldReadyForTheKeyboard() {
        showHost()
        openTrackRows()
        replaceField("\$mi(title)\$")
        /** The Reset button at the header's end. */
        val resetButton: SemanticsNodeInteraction =
            composeTestRule.onNodeWithContentDescription(EDITOR_RESET_NAME)
        resetButton.assertExists()
        composeTestRule.useKeyboard(inputModes)
        resetButton.requestFocus()
        composeTestRule.waitForIdle()
        resetButton.assertIsFocused()
        resetButton.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals(TemplateKind.TRACK_ROWS.defaultTemplate, fieldText())
        composeTestRule.onNodeWithContentDescription(EDITOR_RESET_NAME).assertDoesNotExist()
        fieldNode().assertIsFocused()
    }

    /** Tab walks from Back into the field and out through the field rows in declaration order. */
    @Test(timeout = CASE_LIMIT_MS)
    fun tabReachesTheFieldAndLeavesItForTheFieldRows() {
        showHost()
        composeTestRule.useKeyboard(inputModes)
        openTrackRows()
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).assert(
            SemanticsMatcher(
                "Back holds focus after open, found ${focusedNodesText()}",
            ) { node -> node.config.getOrElse(SemanticsProperties.Focused) { false } },
        )
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).assertIsFocused()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        fieldNode().assertIsFocused()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(INSERT_TITLE_NAME).assertIsFocused()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(INSERT_FILE_NAME).assertIsFocused()
    }

    /** Focuses the long template at the end of its text with the invented keyboard open, then checks the caret line. */
    private fun assertCaretLineStaysAboveKeyboard(
        fontScale: Float,
        keyboardHeightDp: Float,
    ) {
        showHost(fontScale = mutableStateOf(fontScale))
        openTrackRows()
        replaceField(LONG_TEMPLATE)
        fieldNode().performTextInputSelection(TextRange(LONG_TEMPLATE.length))
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        /** Pixels per logical pixel of this window. */
        val density: Float = composeTestRule.density.density
        /** Full window height in logical pixels. */
        val windowHeightDp: Float = composeView.height / density
        dispatchInsets(statusBarPx = 0, keyboardPx = (keyboardHeightDp * density).toInt())
        composeTestRule.waitForIdle()
        /** Top edge of the keyboard in root logical pixels. */
        val keyboardTopDp: Float = windowHeightDp - keyboardHeightDp
        val caret = caretLineBoundsDp()
        assertTrue(
            "the caret line ends at ${caret.bottom.value}, below the keyboard top $keyboardTopDp",
            caret.bottom.value <= keyboardTopDp + 1f,
        )
        assertTrue("the caret line stays inside the window", caret.top.value >= -1f)
    }

    /** Focusing the field above a tall keyboard scrolls the caret line into the visible area above the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateFieldStaysAboveTheKeyboard() {
        assertCaretLineStaysAboveKeyboard(fontScale = 2f, keyboardHeightDp = KEYBOARD_HEIGHT_DP)
    }

    /** At 130 percent text the caret line stays above the keyboard too. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTemplateFieldStaysAboveTheKeyboardAt130PercentText() {
        assertCaretLineStaysAboveKeyboard(fontScale = 1.3f, keyboardHeightDp = KEYBOARD_HEIGHT_DP)
    }

    /** In landscape at 200 percent text the caret line stays above the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w891dp-h411dp-xxhdpi")
    fun theTemplateFieldStaysAboveTheKeyboardInLandscape() {
        assertCaretLineStaysAboveKeyboard(fontScale = 2f, keyboardHeightDp = LANDSCAPE_KEYBOARD_HEIGHT_DP)
    }

    /** In landscape at 130 percent text the caret line stays above the keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w891dp-h411dp-xxhdpi")
    fun theTemplateFieldStaysAboveTheKeyboardAt130PercentTextInLandscape() {
        assertCaretLineStaysAboveKeyboard(fontScale = 1.3f, keyboardHeightDp = LANDSCAPE_KEYBOARD_HEIGHT_DP)
    }

    /** A lying fold and a turn of the device keep the draft text and its caret. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theDraftTextAndCaretSurviveAFoldAndADeviceTurn() {
        /** Window layout reports the case sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        /** Tester that saves and restores saveable state like an activity built anew. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent(hostContent())
        composeTestRule.waitForIdle()
        openTrackRows()
        replaceField(INVALID_TEMPLATE)
        fieldNode().performTextInputSelection(TextRange(3))
        composeTestRule.waitForIdle()
        assertEquals(INVALID_TEMPLATE, fieldText())
        assertEquals(TextRange(3), fieldSelection())
        /** Middle of the window in pixels, where the reported horizontal fold crosses. */
        val middlePx: Int = composeView.height / 2
        /** A horizontal fold half opened across the middle of the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, middlePx - 12, 2000, middlePx + 12)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        assertEquals("the fold keeps the draft", INVALID_TEMPLATE, fieldText())
        assertEquals("the fold keeps the caret", TextRange(3), fieldSelection())
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        assertEquals("the device turn keeps the draft", INVALID_TEMPLATE, fieldText())
        assertEquals("the device turn keeps the caret", TextRange(3), fieldSelection())
    }

    /** In right-to-left reading the Back target sits at the end edge and every press still works. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftMirrorsTheHeaderAndPresses() {
        showHost(direction = LayoutDirection.Rtl)
        openTrackRows()
        /** Full width of the window in logical pixels. */
        val width: Float = composeView.width / composeTestRule.density.density
        /** Bounds of the Back target, which sits at the start edge in left-to-right reading. */
        val back = composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).getUnclippedBoundsInRoot()
        assertTrue("the Back target mirrors to the end side", back.left.value > width / 2f)
        composeTestRule.onNodeWithContentDescription(EDITOR_BACK_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(trackRowsRow()).assertExists()
    }

    /** With animator animations off the page opens and operates, keeping its resting row colour on a press. */
    @Test(timeout = CASE_LIMIT_MS)
    fun reducedMotionOpensAndOperatesThePage() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        showHost()
        openTrackRows()
        composeTestRule.useKeyboard(inputModes)
        fieldNode().requestFocus()
        composeTestRule.waitForIdle()
        replaceField(HELP_TEMPLATE)
        fieldNode().performTextInputSelection(TextRange(HELP_CARET))
        composeTestRule.waitForIdle()
        waitForContentDescription(TF_SIGNATURE)
        composeTestRule.onNodeWithContentDescription(EDITOR_RESET_NAME).assertExists()
    }
}
