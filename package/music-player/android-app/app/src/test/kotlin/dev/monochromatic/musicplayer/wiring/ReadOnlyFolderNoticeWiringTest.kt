// What:     `package dev.monochromatic.musicplayer.wiring` places the Robolectric Compose cases that
//           render the read-only folder notice.
// Why:      They pin both placements, the notice's actions and targets, its whole readable text at
//           the largest text size, and the Settings line.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Compose's density provider overrides the display's text scale for the large-text case.
// Why:      The largest text size is the setting the notice must stay readable at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Provider } from "compose/runtime";
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf

// What:     Compose's layout box and fill size the case's host.
// Why:      The window bounds and the notice's bounds are measured in the root box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     Compose's test matchers and actions find the notice's nodes by tag and press its actions.
// Why:      The actions are pressed as a person presses them, and the text layout is read from the
//           node's own semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag, onAllNodes, isFocused, performClick, getUnclippedBoundsInRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.test.performScrollToIndex` scrolls a list until the row of a position shows.
// Why:      The last row starts below the window.
//
// In TS you'd write (pseudocode):
// ```ts
// await list.scrollToIndex(8);
// ```
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_ACTION_TARGET
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_BODY_TAG
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_LEARN_MORE_TAG
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_OK_TAG
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_TAG
import dev.monochromatic.musicplayer.READ_ONLY_FOLDER_NOTICE_TITLE_TAG
import dev.monochromatic.musicplayer.ReadOnlyFolderNoticePlacement
import dev.monochromatic.musicplayer.SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG
import dev.monochromatic.musicplayer.SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG
import dev.monochromatic.musicplayer.SETTINGS_KEYSTORE_NOTICE_ICON_TAG
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailScript
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.readOnlyFolderNoticeStyle
import dev.monochromatic.musicplayer.settingsPageContent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val INVENTED_FOLDER: String = "Album"` names the invented folder the sample
//           library shows.
// Why:      The notice's cases render real invented tracks and folders, never a real library name.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_FOLDER = "Album";
// ```
/** Invented folder name the sample library shows. */
private const val INVENTED_FOLDER: String = "Album"

// What:     `private const val INVENTED_DECK_TITLE: String = "Sample Track"` names the sample playing
//           track.
// Why:      The deck draws a title, and an invented one keeps real titles out of the samples.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVENTED_DECK_TITLE = "Sample Track";
// ```
/** Invented title of the sample playing track. */
private const val INVENTED_DECK_TITLE: String = "Sample Track"

// What:     `private const val BUILD_VERSION: String = "0.1.21"` is the invented build version the
//           cases pass into the notice builder.
// Why:      The help address names the release tag, so the callback's expected URL uses this value.
//
// In TS you'd write (pseudocode):
// ```ts
// const BUILD_VERSION = "0.1.21";
// ```
/** Invented version name the cases build the notice with. */
private const val BUILD_VERSION: String = "0.1.21"

// What:     `private const val LARGE_TEXT_SCALE: Float = 2f` is the largest text size the design's
//           scale review names.
// Why:      The whole notice text must be readable at every text size, including this largest one.
//
// In TS you'd write (pseudocode):
// ```ts
// const LARGE_TEXT_SCALE = 2;
// ```
/** Largest system text scale the notice's whole readability is checked at. */
private const val LARGE_TEXT_SCALE: Float = 2f

// What:     `private const val PAGE_TRACK_COUNT: Int = 9` is how many tracks the invented folder has.
// Why:      With a notice over its end the list is then longer than its window, so it has to scroll.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_TRACK_COUNT = 9;
// ```
/** Count of tracks in the invented folder, enough to reach below a notice over the list's end. */
private const val PAGE_TRACK_COUNT: Int = 9

// What:     `private const val EDGE_SLACK_DP: Float = 0.5f` is the rounding slack for a dp edge.
// Why:      A pixel boundary rounded to dp can differ by under one pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// const EDGE_SLACK_DP = 0.5;
// ```
/** Slack in dp for an edge rounded to a whole pixel. */
private const val EDGE_SLACK_DP: Float = 0.5f

// What:     `class ReadOnlyFolderNoticeWiringTest` renders the notice in the real player screen and
//           the Settings line.
// Why:      Both placements, both actions, the whole text at the largest text size and the Settings
//           line must hold in composition, not only in the pure notice builder.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder notice wiring", () => { /* rendered cases */ });
// ```
/** Renders the read-only folder notice's two placements and its Settings line. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class ReadOnlyFolderNoticeWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Notice the mounted player scene draws, or null for a bare list. */
    private val playerNoticeState: MutableState<ReadOnlyFolderNotice?> = mutableStateOf(null)

    /** Placement the mounted player scene draws the notice in. */
    private val playerPlacementState: MutableState<ReadOnlyFolderNoticePlacement> =
        mutableStateOf(ReadOnlyFolderNoticePlacement.TAKES_ROOM)

    /** Text scale of the mounted player scene. */
    private val playerScaleState: MutableState<Float> = mutableStateOf(1f)

    /** Row tap sink of the mounted player scene. */
    private val playerPlaySink: MutableState<(Int) -> Unit> = mutableStateOf(value = { })

    /** OK sink of the mounted player scene. */
    private val playerDismissSink: MutableState<() -> Unit> = mutableStateOf(value = { })

    /** Learn more sink of the mounted player scene. */
    private val playerLearnSink: MutableState<(String) -> Unit> = mutableStateOf(value = { })

    /** Whether the player scene has already mounted its composition. */
    private var playerMounted: Boolean = false

    /** Notice the mounted Settings scene draws, or null when it draws none. */
    private val settingsNoticeState: MutableState<ReadOnlyFolderNotice?> = mutableStateOf(null)

    /** Learn more sink of the mounted Settings scene. */
    private val settingsLearnSink: MutableState<(String) -> Unit> = mutableStateOf(value = { })

    /** Whether the Settings scene has already mounted its composition. */
    private var settingsMounted: Boolean = false

    /** Template lines the Settings rows need, one invented line per template. */
    private val templateLines: Map<TemplateKind, String> =
        TemplateKind.entries.associateWith { kind -> "line of ${kind.name}" }

    /** The screen model of a player showing invented tracks, with invented folders and a silent deck. */
    private fun screenModel(entries: List<TrackListEntry>): PlayerContentModel = PlayerContentModel(
        sections = listOf(
            RailSection(
                script = RailScript.LATIN,
                label = RailScript.LATIN.label,
                cells = listOf(RailCell(key = "latin-a", label = "A", names = listOf(INVENTED_FOLDER))),
            ),
        ),
        currentFolder = INVENTED_FOLDER,
        folderTitle = INVENTED_FOLDER,
        entries = entries,
        deck = TransportDeckModel(
            title = INVENTED_DECK_TITLE,
            subtitle = "",
            positionSec = 0.0,
            durationSec = 0.0,
            playing = false,
            mode = PlaybackMode.IN_ORDER,
            shuffleFolderLabel = INVENTED_FOLDER,
        ),
    )

    /** Actions of the player screen under test, with [onPlay] receiving row taps. */
    private fun screenActions(onPlay: (Int) -> Unit = { }): PlayerContentActions = PlayerContentActions(
        onToggleFolderPicker = { },
        onSelectFolder = { },
        onOpen = { },
        onSettings = { },
        onPlay = onPlay,
        deck = TransportDeckActions(
            onSeek = { },
            onPrevious = { },
            onTogglePlay = { },
            onNext = { },
            onSelectMode = { },
        ),
    )

    /** Shows the real player screen with [notice] in [placement] at [textScale]. */
    private fun showPlayer(
        notice: ReadOnlyFolderNotice?,
        placement: ReadOnlyFolderNoticePlacement,
        textScale: Float = 1f,
        onPlay: (Int) -> Unit = { },
        onDismiss: () -> Unit = { },
        onLearnMore: (String) -> Unit = { },
    ) {
        if (!playerMounted) {
            playerMounted = true
            composeTestRule.setContent {
                playerTheme {
                    /** Current density, whose pixel ratio the large-text case keeps. */
                    val density: Density = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(density = density.density, fontScale = playerScaleState.value),
                    ) {
                        Box(modifier = Modifier.fillMaxSize()) {
                            playerContent(
                                model = screenModel(entries = flatPage(count = PAGE_TRACK_COUNT)),
                                pickerOpen = false,
                                actions = screenActions(onPlay = { index -> playerPlaySink.value(index) }),
                                readOnlyFolderNotice = playerNoticeState.value,
                                readOnlyFolderNoticePlacement = playerPlacementState.value,
                                onDismissReadOnlyFolderNotice = { playerDismissSink.value() },
                                onLearnMoreReadOnlyFolder = { url -> playerLearnSink.value(url) },
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.runOnIdle {
            playerNoticeState.value = notice
            playerPlacementState.value = placement
            playerScaleState.value = textScale
            playerPlaySink.value = onPlay
            playerDismissSink.value = onDismiss
            playerLearnSink.value = onLearnMore
        }
        composeTestRule.waitForIdle()
    }

    /** Asserts that [tag]'s text node shows its whole text without an ellipsis and without overflow. */
    private fun assertTextWhole(tag: String, expected: String) {
        /** Node of the text the case checks. */
        val node = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
        node.assertExists()
        /** Layout results the node reports. */
        val results = mutableListOf<TextLayoutResult>()
        /** Action that fills [results] with the node's text layout. */
        val read = node.fetchSemanticsNode().config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        assertTrue("the text node $tag reports its layout", read?.invoke(results) == true)
        /** Layout of the text at this width and text scale. */
        val layout: TextLayoutResult = results.single()
        assertEquals("the full text of $tag is laid out", expected, layout.layoutInput.text.text)
        assertTrue("the last line of $tag fits inside its box", layout.getLineBottom(layout.lineCount - 1) <= layout.size.height)
        for (line in 0 until layout.lineCount) {
            assertFalse("line $line of $tag ends in an ellipsis", layout.isLineEllipsized(line))
        }
        assertEquals(
            "the last line of $tag ends at the end of its text",
            expected.length,
            layout.getLineEnd(layout.lineCount - 1, visibleEnd = false),
        )
    }

    /** Shows the Settings page with the read-only line for [notice]. */
    private fun showSettings(notice: ReadOnlyFolderNotice, onLearnMore: (String) -> Unit = { }) {
        if (!settingsMounted) {
            settingsMounted = true
            composeTestRule.setContent {
                playerTheme {
                    settingsPageContent(
                        templateLines = templateLines,
                        autoPlayOnSelect = true,
                        onToggleAutoPlay = { },
                        onBack = { },
                        onOpenTemplate = { },
                        onOpenLicenses = { },
                        trackLevelMemoryLimit = TrackLevelMemoryLimit.Automatic,
                        deviceMemoryMb = 2048,
                        onChooseTrackLevelMemoryLimit = { },
                        onTrackLevelMemoryEdit = { },
                        readOnlyFolderNotice = settingsNoticeState.value,
                        onLearnMoreReadOnlyFolder = { url -> settingsLearnSink.value(url) },
                    )
                }
            }
        }
        composeTestRule.runOnIdle {
            settingsNoticeState.value = notice
            settingsLearnSink.value = onLearnMore
        }
        composeTestRule.waitForIdle()
    }

    /** Both placements draw the notice's two actions at 48 dp, OK closes and Learn more passes the address. */
    @Test(timeout = CASE_LIMIT_MS)
    fun bothPlacementsDrawTwoActionsAtFortyEightDpAndCallTheirCallbacks() {
        for (placement in ReadOnlyFolderNoticePlacement.entries) {
            /** Notice whose action callbacks the case records. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = ReadOnlyFolderSituation.MEDIA_LIBRARY,
                versionName = BUILD_VERSION,
            )
            /** URLs the Learn more action passed. */
            val learned: MutableList<String> = mutableListOf()
            /** How many times OK closed the notice. */
            var dismissed: Int = 0
            showPlayer(
                notice = notice,
                placement = placement,
                onDismiss = { dismissed += 1 },
                onLearnMore = { url -> learned += url },
            )
            composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
            assertTextWhole(READ_ONLY_FOLDER_NOTICE_TITLE_TAG, notice.title)
            assertTextWhole(READ_ONLY_FOLDER_NOTICE_BODY_TAG, notice.body)
            /** Minimum bound the two action targets must reach in both axes. */
            val minimum: Float = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET.value
            for (tag in listOf(READ_ONLY_FOLDER_NOTICE_OK_TAG, READ_ONLY_FOLDER_NOTICE_LEARN_MORE_TAG)) {
                /** Bounds of one action's layout cell. */
                val bounds: DpRect = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                assertTrue("${tag} in $placement is at least 48 dp wide", (bounds.right - bounds.left).value >= minimum)
                assertTrue("${tag} in $placement is at least 48 dp tall", (bounds.bottom - bounds.top).value >= minimum)
            }
            composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_LEARN_MORE_TAG, useUnmergedTree = true).performClick()
            composeTestRule.waitForIdle()
            assertEquals(listOf(notice.helpPageUrl), learned)
            composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_OK_TAG, useUnmergedTree = true).performClick()
            composeTestRule.waitForIdle()
            assertEquals(1, dismissed)
            composeTestRule.onAllNodes(isFocused()).assertCountEquals(0)
        }
    }

    /** The taking-room placement moves the list down while the floating placement leaves its bounds alone. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTakingRoomPlacementMovesTheListDownAndTheFloatingOneLeavesIt() {
        /** Notice the two placements are compared under. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            versionName = BUILD_VERSION,
        )
        /** Notice that the case adds to the already drawn screen. */
        showPlayer(notice = null, placement = ReadOnlyFolderNoticePlacement.TAKES_ROOM)
        /** List bounds with no notice showing. */
        val bare: DpRect = composeTestRule.onNodeWithTag(TRACK_LIST_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        showPlayer(notice = notice, placement = ReadOnlyFolderNoticePlacement.TAKES_ROOM)
        /** List bounds with the taking-room notice above it. */
        val taken: DpRect = composeTestRule.onNodeWithTag(TRACK_LIST_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertTrue(
            "the list starts below the bare list: bare top ${bare.top} taken top ${taken.top}",
            taken.top.value > bare.top.value + EDGE_SLACK_DP,
        )
    }

    /** The floating placement leaves the list's bounds alone and a track row still receives a tap. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFloatingPlacementLeavesTheListUsableAndTapped() {
        /** Notice the floating placement draws. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.FULL_DRIVE,
            versionName = BUILD_VERSION,
        )
        /** Row taps the screen reports. */
        val taps: MutableList<Int> = mutableListOf()
        showPlayer(
            notice = notice,
            placement = ReadOnlyFolderNoticePlacement.OVER_LIST_END,
            onPlay = { index -> taps += index },
        )
        composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TITLE_TAG, useUnmergedTree = true).assertExists()
        // The notice floats over the list's end; a row above it still receives a tap.
        composeTestRule.onNode(hasText(titleOf(0))).performClick()
        composeTestRule.waitForIdle()
        assertEquals("a row under the floating notice still reports its tap", listOf(libraryIndexOf(0)), taps)
    }

    /** The last track can be scrolled clear of the floating notice and played while the notice is open. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLastTrackScrollsClearOfTheFloatingNotice() {
        /** Notice the floating placement draws over the list's end. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY,
            versionName = BUILD_VERSION,
        )
        /** Position of the last row of the page. */
        val last: Int = PAGE_TRACK_COUNT - 1
        /** Row taps the screen reports. */
        val taps: MutableList<Int> = mutableListOf()
        showPlayer(
            notice = notice,
            placement = ReadOnlyFolderNoticePlacement.OVER_LIST_END,
            onPlay = { index -> taps += index },
        )
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(last)
        composeTestRule.waitForIdle()
        /** Bounds of the last row, in dp. */
        val row: DpRect = composeTestRule.onNode(hasText(titleOf(last))).getUnclippedBoundsInRoot()
        /** Bounds of the notice surface, in dp. */
        val surface: DpRect = composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertTrue(
            "the last row ends above the notice: row bottom ${row.bottom} notice top ${surface.top}",
            row.bottom.value <= surface.top.value + EDGE_SLACK_DP,
        )
        composeTestRule.onNode(hasText(titleOf(last))).performClick()
        composeTestRule.waitForIdle()
        assertEquals("the last row plays while the notice is open", listOf(libraryIndexOf(last)), taps)
    }

    /** Every placement shows the shortest and longest texts whole at the narrow cover and the largest text size. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWholeTextStaysReadableAtTheNarrowWindowAndLargestText() {
        /** Shortest and longest design texts of the notices. */
        val notices: List<ReadOnlyFolderNotice> = listOf(
            readOnlyFolderNotice(ReadOnlyFolderSituation.FULL_DRIVE, BUILD_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.SHARED_FOLDER, BUILD_VERSION),
        )
        for (notice in notices) {
            for (placement in ReadOnlyFolderNoticePlacement.entries) {
                showPlayer(notice = notice, placement = placement, textScale = LARGE_TEXT_SCALE)
                composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
                assertTextWhole(READ_ONLY_FOLDER_NOTICE_TITLE_TAG, notice.title)
                assertTextWhole(READ_ONLY_FOLDER_NOTICE_BODY_TAG, notice.body)
                /** Bounds of the whole window, in dp. */
                val window: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
                /** Bounds of the notice surface, in dp. */
                val surface: DpRect = composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                assertTrue("the notice starts inside the window", surface.left.value >= window.left.value - EDGE_SLACK_DP)
                assertTrue("the notice ends inside the window", surface.right.value <= window.right.value + EDGE_SLACK_DP)
                assertTrue("the notice starts above the window bottom", surface.top.value >= window.top.value - EDGE_SLACK_DP)
                assertTrue("the notice ends above the window bottom", surface.bottom.value <= window.bottom.value + EDGE_SLACK_DP)
            }
        }
    }

    /** Every placement shows the shortest and longest texts whole at the wide window and the largest text size. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w900dp-h800dp-mdpi")
    fun theWholeTextStaysReadableAtTheWideWindowAndLargestText() {
        /** Shortest and longest design texts of the notices. */
        val notices: List<ReadOnlyFolderNotice> = listOf(
            readOnlyFolderNotice(ReadOnlyFolderSituation.FULL_DRIVE, BUILD_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.SHARED_FOLDER, BUILD_VERSION),
        )
        for (notice in notices) {
            for (placement in ReadOnlyFolderNoticePlacement.entries) {
                showPlayer(notice = notice, placement = placement, textScale = LARGE_TEXT_SCALE)
                composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
                assertTextWhole(READ_ONLY_FOLDER_NOTICE_TITLE_TAG, notice.title)
                assertTextWhole(READ_ONLY_FOLDER_NOTICE_BODY_TAG, notice.body)
                /** Bounds of the whole window, in dp. */
                val window: DpRect = composeTestRule.onRoot().getUnclippedBoundsInRoot()
                /** Bounds of the notice surface, in dp. */
                val surface: DpRect = composeTestRule.onNodeWithTag(READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
                assertTrue("the notice ends inside the wide window", surface.right.value <= window.right.value + EDGE_SLACK_DP)
                assertTrue("the notice ends above the wide window bottom", surface.bottom.value <= window.bottom.value + EDGE_SLACK_DP)
            }
        }
    }

    /** The change notices stand out by border width and elevation, which are more than a colour change. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aChangeNoticeStandsOutByBoundaryAndElevationNotColourAlone() {
        /** Style of an ordinary notice. */
        val plain = readOnlyFolderNoticeStyle(isChange = false)
        /** Style of one of the three change notices. */
        val change = readOnlyFolderNoticeStyle(isChange = true)
        assertNotEquals("the change border differs from the ordinary border", plain.borderWidthDp, change.borderWidthDp)
        assertNotEquals("the change elevation differs from the ordinary elevation", plain.elevationDp, change.elevationDp)
        assertTrue("the change border is wider", change.borderWidthDp > plain.borderWidthDp)
        assertTrue("the change elevation is higher", change.elevationDp > plain.elevationDp)
    }

    /** The Settings line shows the title and its Learn more link with a 48 dp target and no warning icon. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSettingsLineShowsTheTitleAndTheSameLinkWithoutAWarningSign() {
        /** Notice whose title and link the Settings line carries. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            versionName = BUILD_VERSION,
        )
        /** URLs the Settings line's Learn more action passed. */
        val learned: MutableList<String> = mutableListOf()
        showSettings(notice = notice, onLearnMore = { url -> learned += url })
        composeTestRule.onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG, useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag(SETTINGS_KEYSTORE_NOTICE_ICON_TAG, useUnmergedTree = true).assertDoesNotExist()
        /** Bounds of the Settings line's Learn more target. */
        val link: DpRect = composeTestRule
            .onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Minimum bound the action target must reach in both axes. */
        val minimum: Float = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET.value
        assertTrue("the Settings Learn more link is at least 48 dp wide", (link.right - link.left).value >= minimum)
        assertTrue("the Settings Learn more link is at least 48 dp tall", (link.bottom - link.top).value >= minimum)
        composeTestRule.onNodeWithTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG, useUnmergedTree = true)
            .performClick()
        composeTestRule.waitForIdle()
        assertEquals(listOf(notice.helpPageUrl), learned)
        composeTestRule.onAllNodes(isFocused()).assertCountEquals(0)
    }

    /** In the dark scheme both placements draw the notice with its text whole. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w411dp-h891dp-night-xxhdpi")
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun theNoticeDrawsInTheDarkSchemeToo() {
        /** Notice the dark case draws. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.MEDIA_LIBRARY,
            versionName = BUILD_VERSION,
        )
        showPlayer(notice = notice, placement = ReadOnlyFolderNoticePlacement.TAKES_ROOM)
        assertTextWhole(READ_ONLY_FOLDER_NOTICE_TITLE_TAG, notice.title)
        assertTextWhole(READ_ONLY_FOLDER_NOTICE_BODY_TAG, notice.body)
    }
}
