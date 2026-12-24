// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose
//           cases that render the keystore notices.
// Why:      They show that each notice appears with both a shape and its text in the
//           existing feedback overlay and in Settings, and that it follows the theme.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Compose test imports supply the rule, node matchers, and assertions.
// Why:      The cases read what the composed screen shows instead of inspecting source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, onNodeWithText } from "compose/ui/test";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.FEEDBACK_ICON_TAG
import dev.monochromatic.musicplayer.FEEDBACK_OVERLAY_TAG
import dev.monochromatic.musicplayer.FEEDBACK_TEXT_MAX_LINES
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_ICON_TAG
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_TAG
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT
import dev.monochromatic.musicplayer.core.KEYSTORE_NOTICE_NO_KEYSTORE_TEXT
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.feedbackOverlay
import dev.monochromatic.musicplayer.feedbackOverlayPlacement
import dev.monochromatic.musicplayer.keystoreFeedbackMessages
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.settingsPageContent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifiers of a folded cover in the system's light theme. */
private const val LIGHT_COVER: String = "w411dp-h891dp-xxhdpi"

/** Qualifiers of a folded cover in the system's dark theme. */
private const val DARK_COVER: String = "w411dp-h891dp-night-xxhdpi"

/** Qualifiers of the narrowest window that draws the two-pane layout, at the Fold's inner-display density. */
private const val NARROW_UNFOLDED: String = "w600dp-h800dp-xxhdpi"

/** Crease width the Fold reports for its vertical fold in pixels, as a line of no width. */
private const val NARROW_CREASE_WIDTH_PX: Float = 0f

/** Slack in dp for an edge rounded to a whole pixel. */
private const val EDGE_SLACK_DP: Float = 0.5f

// What:     `class KeystoreNoticeWiringTest` renders the settings line and overlay notices.
// Why:      Both surfaces must show each state through text and a warning shape, and the
//           settings line must appear only when its decision flag is true.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("keystore notice wiring", () => { /* rendered cases */ });
// ```
/** Renders the settings-only line and the player notice pill in the real theme. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = LIGHT_COVER)
class KeystoreNoticeWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Template lines the Settings rows need, one invented line per template. */
    private val templateLines: Map<TemplateKind, String> =
        TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }

    /** Shows the Settings page with or without the no-keystore line. */
    private fun showSettings(showNoKeystoreNotice: Boolean) {
        composeTestRule.setContent {
            playerTheme {
                settingsPageContent(
                    templateLines = templateLines,
                    autoPlayOnSelect = true,
                    onToggleAutoPlay = { },
                    onBack = { },
                    onOpenTemplate = { },
                    onOpenLicenses = { },
                    onOpenPermissions = { },
                    trackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
                    deviceMemoryMb = 2048,
                    onChooseTrackLevelMemoryLimit = { },
                    onTrackLevelMemoryEdit = { },
                    showNoKeystoreNotice = showNoKeystoreNotice,
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The settings line shows its text and warning icon, and is absent when its flag is false. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineShowsTextAndWarningIconOnlyWhenFlagged() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** In the system dark theme the settings line still shows its text and warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = DARK_COVER)
    fun theSettingsLineShowsInTheDarkSchemeToo() {
        showSettings(showNoKeystoreNotice = true)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT).assertExists()
    }

    /** With the flag false Settings carries neither the line nor its warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineIsAbsentWhenFlaggedFalse() {
        showSettings(showNoKeystoreNotice = false)
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_TAG).assertDoesNotExist()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onAllNodes(hasText(KEYSTORE_NOTICE_NO_KEYSTORE_TEXT)).assertCountEquals(0)
    }

    /** Both player notices draw their warning shape beside their text in the overlay. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayerNoticesDrawWarningShapeAndText() {
        /** Decision showing both Android-reachable player notices at once. */
        val decision = KeystoreNoticeDecision(measuringAgain = true, lastTrackNotReopened = true)
        composeTestRule.setContent {
            playerTheme {
                MaterialTheme {
                    feedbackOverlay(
                        messages = keystoreFeedbackMessages(decision),
                        onDismiss = { },
                        onAction = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodesWithTag(FEEDBACK_ICON_TAG, useUnmergedTree = true).assertCountEquals(2)
        composeTestRule.onAllNodes(hasText("Measuring again:", substring = true)).assertCountEquals(1)
        composeTestRule.onAllNodes(hasText("The last track couldn't be reopened")).assertCountEquals(1)
    }

    /** The measuring-again notice shows its whole text at the narrowest two-pane overlay width. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = NARROW_UNFOLDED)
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun theMeasuringAgainNoticeShowsItsWholeTextAtTheNarrowestOverlayWidth() {
        /** Decision showing the measuring-again notice alone. */
        val decision = KeystoreNoticeDecision(measuringAgain = true)
        composeTestRule.setContent {
            playerTheme {
                MaterialTheme {
                    Box(modifier = Modifier.fillMaxSize()) {
                        feedbackOverlayPlacement(
                            deckHeightDp = 0.dp,
                            unfolded = true,
                            creaseWidthPx = NARROW_CREASE_WIDTH_PX,
                        ) {
                            feedbackOverlay(
                                messages = keystoreFeedbackMessages(decision),
                                onDismiss = { },
                                onAction = { },
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Bounds of the whole test window, in dp. */
        val window: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        /** Distance the left pane keeps clear of the crease at its end edge, in dp. */
        val clearanceEndDp: Float = leftPaneClearance(
            creaseWidthPx = NARROW_CREASE_WIDTH_PX,
            density = composeTestRule.density.density,
        ).endDp
        /** Bounds of the overlay's container, in dp. */
        val overlay: DpRect = composeTestRule
            .onNodeWithTag(FEEDBACK_OVERLAY_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Width the container must take: half the window less the crease clearance. */
        val expectedOverlayWidth: Float = (window.right - window.left).value / 2f - clearanceEndDp
        assertEquals(
            "the overlay container takes the narrowest two-pane width",
            expectedOverlayWidth,
            (overlay.right - overlay.left).value,
            EDGE_SLACK_DP,
        )
        /** Semantics node of the notice's text, whose layout the test reads. */
        val textNode = composeTestRule
            .onNodeWithText(KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT, useUnmergedTree = true)
            .fetchSemanticsNode()
        /** Layout results the text node reports. */
        val results = mutableListOf<TextLayoutResult>()
        /** Action that fills [results] with the node's text layout. */
        val read = textNode.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        assertTrue("the notice text reports its layout", read?.invoke(results) == true)
        /** Layout of the measuring-again notice text at that width. */
        val layout: TextLayoutResult = results.single()
        assertTrue(
            "the whole notice wraps past ${FEEDBACK_TEXT_MAX_LINES} lines at this width, measured ${layout.lineCount}",
            layout.lineCount > FEEDBACK_TEXT_MAX_LINES,
        )
        for (line in 0 until layout.lineCount) {
            assertFalse("line $line of the notice ends in an ellipsis", layout.isLineEllipsized(line))
        }
        assertFalse("the notice text overflows its box", layout.hasVisualOverflow)
        assertEquals(
            "the last laid-out line ends at the end of the notice text",
            KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT.length,
            layout.getLineEnd(layout.lineCount - 1, visibleEnd = false),
        )
    }
}
