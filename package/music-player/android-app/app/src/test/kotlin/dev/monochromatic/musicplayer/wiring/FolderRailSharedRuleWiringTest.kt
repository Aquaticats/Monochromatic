//! What a listener sees on the folder picker rail and headings: accented letters, including composed Vietnamese
//! letters above U+024F, stand under their plain Latin letter, and names of every writing system land in the same
//! section and cell the shared folder-rail crate names.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Width of the picker under test, in dp. */
private const val PICKER_WIDTH_DP: Int = 360

/** Height of the picker under test, in dp, tall enough to show one letter's heading and its names. */
private const val PICKER_HEIGHT_DP: Int = 720

/** Longest wait, in milliseconds, for one library to show in the picker. */
private const val SHOW_WAIT_MS: Long = 10_000

/** One folder name, its script's expected cell label, and the test's readable name. */
private data class RailLetterCase(
    /** The invented folder name shown and filed. */
    val name: String,
    /** The rail cell label and heading the shared folder-rail rule gives this name. */
    val label: String,
    /** What the case covers, for assertion messages. */
    val covers: String,
)

/**
 * Names in every script and accented-letter case the shared folder-rail crate's comparison covers.
 *
 * The expected labels are the crate's answers for the same names in `folder-rail/src/folder_rail_tests.rs`, so an
 * Android side that drifts from the shared rule fails here on what a listener sees.
 */
private val SHARED_CASES: List<RailLetterCase> = listOf(
    RailLetterCase("Émilie Simon", "E", "Latin accented capital E"),
    RailLetterCase("E\u0301milie", "E", "Latin decomposed E with acute"),
    RailLetterCase("Ếmilie", "E", "composed Vietnamese E with circumflex and acute"),
    RailLetterCase("e\u0323\u0302milie", "E", "decomposed Vietnamese lower e with dot below and circumflex"),
    RailLetterCase("Ộm", "O", "composed Vietnamese O with circumflex and dot below"),
    RailLetterCase("Ḅar", "B", "Latin Extended Additional B with dot below"),
    RailLetterCase("Øystein", "Ø", "distinct letter without a plain base"),
    RailLetterCase("Æon", "Æ", "distinct letter without a plain base"),
    RailLetterCase("Œuvre", "Œ", "distinct letter without a plain base"),
    RailLetterCase("Ǽx", "Ǽ", "distinct letter without a plain base"),
    RailLetterCase("ßx", "SS", "sharp s uppercased"),
    RailLetterCase("İstanbul", "I", "Turkish dotted capital I"),
    RailLetterCase("ıi", "I", "Turkish dotless lower i"),
    RailLetterCase("Kx", "#", "Kelvin sign stays in the catch-all"),
    RailLetterCase("Ångström", "A", "Latin-1 ring above folds to A"),
    RailLetterCase("нан", "Н", "Cyrillic lower n"),
    RailLetterCase("йод", "Й", "Cyrillic short I"),
    RailLetterCase("и\u0306од", "И", "Cyrillic decomposed short I keeps its own letter"),
    RailLetterCase("あいさつ", "あ", "hiragana row"),
    RailLetterCase("ヴィオラ", "漢", "katakana outside the kana rows"),
    RailLetterCase("漢字", "漢", "kanji cell"),
    RailLetterCase("Γάμμα", "Γ", "Greek capital gamma"),
    RailLetterCase("Αλφα", "Α", "Greek capital alpha"),
    RailLetterCase("αβ", "Α", "Greek lower alpha shares its capital"),
    RailLetterCase("한국", "한", "Hangul syllable"),
    RailLetterCase("가나", "가", "Hangul syllable"),
    RailLetterCase("123", "#", "digit-led name"),
    RailLetterCase("!wow", "#", "symbol-led name"),
    RailLetterCase("😀x", "#", "emoji-led name"),
)

/** Renders the picker with a mutable library and checks the drawn rail, heading and folder name. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h720dp-xhdpi")
class FolderRailSharedRuleWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the cases replace. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the window expects. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** One invented track whose folder is [name], so the library lists that one folder. */
    private fun trackInFolder(name: String): Track =
        Track(uri = "content://invented/tree/rail/$name/document/0", displayPath = "$name/${titleOf(0)}.mp3")

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker(): SemanticsMatcher = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Nodes matching [matcher] that the layout placed on the screen. */
    private fun placedNodes(matcher: SemanticsMatcher): List<SemanticsNode> =
        composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced }

    /** Counts placed nodes inside the picker that carry [text] and satisfy [matcher]. */
    private fun countOf(text: String, matcher: SemanticsMatcher): Int =
        placedNodes(hasText(text) and matcher and inPicker()).size

    /** Replaces the shown library with [library] and waits until its one name stands in the picker. */
    private fun showLibrary(library: List<String>) {
        composeTestRule.runOnIdle { controller.openLibrary(library.map { name -> trackInFolder(name) }) }
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            placedNodes(hasText(library.first()) and inPicker()).isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Shows the window with [first] as its library and opens the folder picker on the folded cover. */
    private fun openPicker(first: String) {
        controller.openLibrary(listOf(trackInFolder(first)))
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(PICKER_WIDTH_DP.dp, PICKER_HEIGHT_DP.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(first)).performClick()
        composeTestRule.waitForIdle()
    }

    /** Asserts that the name stands in the picker. */
    private fun assertShown(name: String) {
        composeTestRule.onNode(hasText(name) and inPicker(), useUnmergedTree = true).assertIsDisplayed()
    }

    /** Confirms the rail cell, heading and shown name for one case. */
    private fun assertCase(letterCase: RailLetterCase) {
        showLibrary(listOf(letterCase.name))
        val message = "${letterCase.covers}: ${letterCase.name} should stand under ${letterCase.label}"
        val radio = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton)
        val heading = SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)
        assertEquals(message, 1, countOf(letterCase.label, radio))
        assertEquals(message, 1, countOf(letterCase.label, heading))
        assertShown(letterCase.name)
    }

    /** Names in every script and accented-letter case stand under the shared rule's rail cell and heading. */
    @Test
    fun namesOfEveryScriptAndAccentedLetterStandUnderTheSharedRule() {
        openPicker(SHARED_CASES.first().name)
        for (letterCase in SHARED_CASES) {
            assertCase(letterCase)
        }
    }

    /** Composed Vietnamese and Latin Extended Additional names join the plain letter's one cell and heading. */
    @Test
    fun composedVietnameseNamesJoinThePlainLettersOneCellAndHeading() {
        openPicker("Echo")
        /** The library whose names share and split rail cells. */
        val library = listOf("Echo", "Ếmilie", "Émilie Simon", "Ộm", "Oscar", "Øystein", "Zebra")
        showLibrary(library)
        val radio = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton)
        val heading = SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)
        for (letter in listOf("E", "O", "Ø", "Z")) {
            assertEquals("rail cell $letter", 1, countOf(letter, radio))
            assertEquals("heading $letter", 1, countOf(letter, heading))
        }
        assertEquals("no catch-all cell", 0, countOf("#", radio))
        for (name in library) {
            assertShown(name)
        }
    }
}
