// Wiring cases of the player's generated headers through the real app: the folder trigger's words, role and state,
// the Search, Open and Settings actions at 48 dp, the top inset that clears the status bar and camera hole, and the
// lying-fold hop of the unfolded pane headers.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.provider.Settings
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LocalAppTextSizes
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TextSizeElement
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.unfoldedFoldersHeader
import dev.monochromatic.musicplayer.unfoldedTrackHeader
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifiers of a phone at one physical pixel per dp, so one pixel is one dp. */
private const val PHONE_QUALIFIERS: String = "w411dp-h891dp-mdpi"

/** Narrow cover width in dp, the pill's picture-alone room for the middle folder. */
private const val NARROW_COVER_DP: Int = 360

/** Cover width in dp where the middle folder fits beside the short word. */
private const val MIDDLE_COVER_DP: Int = 420

/** Wide cover width in dp where the middle folder fits beside the full label. */
private const val WIDE_COVER_DP: Int = 520

/** Qualifier of a window wide enough for the unfolded pane cases at one physical pixel per dp. */
private const val UNFOLDED_QUALIFIERS: String = "w900dp-h800dp-mdpi"

/** Smallest touch target side in dp. */
private const val MIN_TARGET_DP: Float = 48f

/** Slack in dp for an edge rounded to a whole pixel; a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Top inset of the invented status bar in pixels. */
private const val STATUS_BAR_TOP_PX: Int = 30

/** Top inset of the invented camera cutout in pixels, larger than the status bar. */
private const val CAMERA_CUTOUT_TOP_PX: Int = 80

/** Invented folder name of the header cases. */
private const val FOLDER_NAME: String = "Aster Vale"

/** Invented long folder name that no header room fits whole. */
private const val LONG_FOLDER_NAME: String = "Aster Vale Studio and the long way home"

/** Invented folder name wide enough to spend the Open action's second word. */
private const val MIDDLE_FOLDER_NAME: String = "Aster Vale Records"

/** The middle ellipsis a cut title draws between its head and tail. */
private const val MIDDLE_ELLIPSIS: String = "…"

/** Invented folder name of the second page, so the shared prefix trim keeps the folder names. */
private const val OTHER_FOLDER_NAME: String = "Birch Row"

/** Bottom edge of the invented lying-fold band in pixels, across the first row of a header. */
private const val LYING_BAND_BOTTOM_PX: Int = 40

/** Largest pane-title size in sp the Text size setting allows. */
private const val MAXIMUM_SP: Int = 32

/** Spoken name of the shared Open action. */
private const val OPEN_ACTION_SPOKEN: String = "Open folder"

/** Spoken name of the Search action. */
private const val SEARCH_SPOKEN: String = "Search music"

/** Spoken name of the Settings action. */
private const val SETTINGS_SPOKEN: String = "Settings"

/** Longest Tab walk of the order case, one full round of the cover's focusable stops. */
private const val MAXIMUM_TAB_STOPS: Int = 60

/** Renders the player through the real host and the generated headers directly over the real composition. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_QUALIFIERS)
class GeneratedPlayerHeadersWiringTest {
    /** Compose test rule that hosts each case's content. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a reporting engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Count of folder chooser openings the host reported. */
    private var chooseCount: Int = 0

    /** Input mode manager of the composition, which the keyboard cases switch. */
    private lateinit var inputModes: InputModeManager

    /** Saves the track-row template so the host reads rows, and clears any waiting notification question. */
    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        /** Application context that holds the saved settings. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
    }

    /** Shows the real player host over a small invented library. */
    private fun showPlayerHost() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { chooseCount += 1 },
                    libraryName = FOLDER_NAME,
                )
            }
        }
        composeTestRule.runOnIdle {
            controller.openLibrary(
                listOf(
                    Track(uri = "content://invented/0", displayPath = "$FOLDER_NAME/${titleOf(0)}.mp3"),
                    Track(uri = "content://invented/1", displayPath = "$OTHER_FOLDER_NAME/${titleOf(1)}.mp3"),
                ),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Returns the one placed node with content description [name]. */
    private fun placedDescription(name: String): androidx.compose.ui.semantics.SemanticsNode =
        composeTestRule.onAllNodesWithContentDescription(name)
            .fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }

    /** Returns the placed box of the one node with content description [name]. */
    private fun placedBounds(name: String): Rect {
        /** The placed node itself. */
        val node = placedDescription(name)
        return Rect(offset = node.positionInRoot, size = Size(node.size.width.toFloat(), node.size.height.toFloat()))
    }

    /** Asserts the placed node with description [name] is a button and at least 48 dp by 48 dp. */
    private fun assertButtonAtLeastTarget(name: String) {
        /** Placed node of the named control. */
        val node = placedDescription(name)
        assert(node.config.getOrNull(SemanticsProperties.Role) == Role.Button) {
            "$name has role ${node.config.getOrNull(SemanticsProperties.Role)}"
        }
        /** Bounds of the control in root pixels, which are dp at this density. */
        val bounds = placedBounds(name)
        assertTrue(
            "$name is ${bounds.width} by ${bounds.height} dp",
            bounds.width >= MIN_TARGET_DP - EDGE_SLACK_DP && bounds.height >= MIN_TARGET_DP - EDGE_SLACK_DP,
        )
    }

    /** The cover header's controls speak their shared names and the trigger reports its open state. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCoverHeaderControlsSpeakAndAct() {
        showPlayerHost()
        assertButtonAtLeastTarget(OPEN_ACTION_SPOKEN)
        assertButtonAtLeastTarget(SEARCH_SPOKEN)
        assertButtonAtLeastTarget(SETTINGS_SPOKEN)
        /** Spoken name of the folder trigger. */
        val triggerSpoken: String = folderTriggerContentDescription(FOLDER_NAME)
        assertButtonAtLeastTarget(triggerSpoken)
        /** The trigger node that publishes the expanded or collapsed state. */
        val trigger = composeTestRule.onNodeWithContentDescription(triggerSpoken)
        trigger.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Collapsed"))
        trigger.performClick()
        composeTestRule.waitForIdle()
        trigger.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Expanded"))
        trigger.performClick()
        composeTestRule.waitForIdle()
        trigger.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Collapsed"))
        composeTestRule.onNodeWithContentDescription(OPEN_ACTION_SPOKEN).performClick()
        composeTestRule.waitForIdle()
        assertEquals("folder chooser openings", 1, chooseCount)
    }

    /** A chosen folder without tracks keeps its name and its trigger switched off. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTriggerIsSwitchedOffWithoutFoldersToPick() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    libraryName = FOLDER_NAME,
                    folderOpen = true,
                )
            }
        }
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(FOLDER_NAME))
            .assertIsNotEnabled()
    }

    /** The cover header sits below the status bar and the camera cutout above it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCoverHeaderClearsTheStatusBarAndCameraCutout() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.fillMaxSize()) {
                        coverTopRow(
                            folderTitle = FOLDER_NAME,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** View Compose draws into, which receives the invented window insets. */
        val view: View = (
            composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode().root as ViewRootForTest
        ).view
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, STATUS_BAR_TOP_PX, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.displayCutout(), Insets.of(0, CAMERA_CUTOUT_TOP_PX, 0, 0))
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
        /** Top edge of the folder trigger in root pixels, which are dp here. */
        val triggerTop: Float = composeTestRule
            .onNodeWithContentDescription(folderTriggerContentDescription(FOLDER_NAME))
            .getUnclippedBoundsInRoot().top.value
        assertTrue(
            "the folder trigger starts at $triggerTop dp, not below the camera cutout at $CAMERA_CUTOUT_TOP_PX dp",
            triggerTop >= CAMERA_CUTOUT_TOP_PX - EDGE_SLACK_DP,
        )
        /** Top edge of Search in root pixels. */
        val searchTop: Float = composeTestRule
            .onNodeWithContentDescription(SEARCH_SPOKEN)
            .getUnclippedBoundsInRoot().top.value
        assertTrue(
            "Search starts at $searchTop dp, not below the camera cutout at $CAMERA_CUTOUT_TOP_PX dp",
            searchTop >= CAMERA_CUTOUT_TOP_PX - EDGE_SLACK_DP,
        )
    }

    /** Both unfolded pane headers move below a lying fold's hinge band that would cut their titles. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED_QUALIFIERS)
    fun theUnfoldedHeadersHopBelowALyingFoldsBand() {
        /** The band the test hands over, starting with none. */
        val band = mutableStateOf<TabletopBand?>(null)
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                    LocalTabletopBand provides band.value,
                ) {
                    Row(modifier = Modifier.fillMaxSize()) {
                        Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                            unfoldedFoldersHeader(title = FOLDER_NAME, onOpen = { })
                        }
                        Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                            unfoldedTrackHeader(folderTitle = FOLDER_NAME, onSettings = { }, onSearch = { })
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Bounds of both pane titles, which speak the whole folder name (D226). */
        fun titleTops(): List<Float> = composeTestRule
            .onAllNodes(hasContentDescription(FOLDER_NAME), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .map { node -> node.boundsInRoot.top }
        /** Title tops before the band arrives, which must touch the band for the control to mean anything. */
        val before: List<Float> = titleTops()
        assertEquals("two pane titles", 2, before.size)
        assertTrue("control: the band cuts a title", before.any { top -> top < LYING_BAND_BOTTOM_PX })
        composeTestRule.runOnIdle {
            band.value = TabletopBand(topPx = 0, bottomPx = LYING_BAND_BOTTOM_PX)
        }
        composeTestRule.waitForIdle()
        /** Title tops after the band arrived. */
        val after: List<Float> = titleTops()
        for (top in after) {
            assertTrue(
                "a pane title starts at $top px, inside the lying fold band that ends at $LYING_BAND_BOTTOM_PX px",
                top >= LYING_BAND_BOTTOM_PX - EDGE_SLACK_DP,
            )
        }
    }

    /** The header controls activate from the keyboard with Enter and Space. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHeaderControlsActivateFromTheKeyboard() {
        showPlayerHost()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** Spoken name of the folder trigger. */
        val triggerSpoken: String = folderTriggerContentDescription(FOLDER_NAME)
        /** The folder trigger node. */
        val trigger = composeTestRule.onNodeWithContentDescription(triggerSpoken)
        trigger.requestFocus()
        trigger.assertIsFocused()
        trigger.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        trigger.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Expanded"))
        /** The shared Open action node. */
        val open = composeTestRule.onNodeWithContentDescription(OPEN_ACTION_SPOKEN)
        open.requestFocus()
        open.assertIsFocused()
        open.performKeyInput { pressKey(Key.Spacebar) }
        composeTestRule.waitForIdle()
        assertEquals("folder chooser openings", 1, chooseCount)
    }

    /** In a right-to-left window the header mirrors: the trigger stands at the right and Settings at the left. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHeaderMirrorsRightToLeft() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Rtl,
                ) {
                    Box(modifier = Modifier.fillMaxWidth()) {
                        coverTopRow(
                            folderTitle = FOLDER_NAME,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Centre of the folder trigger in root pixels. */
        val triggerCentre: Float = composeTestRule
            .onNodeWithContentDescription(folderTriggerContentDescription(FOLDER_NAME))
            .getUnclippedBoundsInRoot().let { bounds -> (bounds.left.value + bounds.right.value) / 2f }
        /** Centre of the Settings action in root pixels. */
        val settingsCentre: Float = composeTestRule
            .onNodeWithContentDescription(SETTINGS_SPOKEN)
            .getUnclippedBoundsInRoot().let { bounds -> (bounds.left.value + bounds.right.value) / 2f }
        assertTrue(
            "the trigger centre $triggerCentre px is not right of the Settings centre $settingsCentre px",
            triggerCentre > settingsCentre,
        )
    }

    /**
     * Tab walks the cover's folder trigger and Open pill first, then its track list, then the transport deck, and
     * reaches Search and Settings in the same round. What this checks now: the listener's stops in each drawing. The
     * hand-written pages take Search and Settings before the list; the generated window takes them after the deck, in
     * the desktop's order, so their place among the list and deck is not asserted.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theTabKeyWalksTheHeaderThenTheListThenTheDeck() {
        showPlayerHost()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** Whether the node or an ancestor carries [tag]. */
        fun hasAncestorTag(node: SemanticsNode, tag: String): Boolean {
            var current: SemanticsNode? = node
            while (current != null) {
                if (current.config.getOrNull(SemanticsProperties.TestTag) == tag) return true
                current = current.parent
            }
            return false
        }
        /** Whether the node or a descendant carries [tag]: the generated stop round the drawn list. */
        fun hasDescendantTag(node: SemanticsNode, tag: String): Boolean =
            node.children.any { child ->
                child.config.getOrNull(SemanticsProperties.TestTag) == tag || hasDescendantTag(child, tag)
            }
        /** Spoken words of the focused node: its content descriptions and texts. */
        fun wordsOf(node: SemanticsNode): String =
            (node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
                node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { text -> text.text })
                .joinToString(" | ")
        /** Spoken names of the four cover header controls, all stops of one round. */
        val headerNames: List<String> = listOf(
            folderTriggerContentDescription(FOLDER_NAME),
            OPEN_ACTION_SPOKEN,
            SEARCH_SPOKEN,
            SETTINGS_SPOKEN,
        )
        /** Spoken names of the header actions, whose place differs between the two drawings (see the case note). */
        val actionNames: List<String> = listOf(SEARCH_SPOKEN, SETTINGS_SPOKEN)
        /** Spoken words of the transport deck's stops, as a listener hears them in either drawing. */
        val deckNames: List<String> = listOf(
            "Track position", "Previous track", "Next track", "Repeat track", "Play in order", "Shuffle",
            "Show playing track", "Play",
        )
        /** Stop of the Tab walk: spoken words, region number (header 0, list 1, deck 2, actions 3) and semantics id. */
        data class Stop(val words: String, val region: Int, val id: Int)
        /** Stops found so far, in Tab order, keeping only the header, list, deck and actions regions. */
        val stops = mutableListOf<Stop>()
        /** Semantics id of the first focused stop, which ends one full round. */
        var firstId: Int? = null
        for (press in 0 until MAXIMUM_TAB_STOPS) {
            composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
            /** Nodes that hold keyboard focus after this Tab press. */
            val focused = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes()
            if (focused.isEmpty()) continue
            /** The one focused node. */
            val node = focused.single()
            if (firstId == null) firstId = node.id
            if (node.id == firstId && stops.isNotEmpty()) break
            /** Spoken words of this focused node. */
            val words = wordsOf(node)
            /** Region of the focused stop by what a listener hears: deck 2, track list 1, header 0, actions 3, else -1. */
            val region = when {
                hasAncestorTag(node, TRACK_LIST_TAG) || hasDescendantTag(node, TRACK_LIST_TAG) -> 1
                hasAncestorTag(node, TRANSPORT_DECK_TAG) -> 2
                actionNames.any { name -> words.contains(name) } -> 3
                headerNames.any { name -> words.contains(name) } -> 0
                deckNames.any { name -> words.contains(name) } -> 2
                else -> -1
            }
            if (region >= 0) stops.add(Stop(words = words, region = region, id = node.id))
        }
        assertTrue("the Tab walk found stops: ${stops.map { stop -> stop.words }}", stops.isNotEmpty())
        /** First stop index whose words hold [words], or -1. */
        fun at(words: String): Int = stops.indexOfFirst { stop -> stop.words.contains(words) }
        /** First stop index in region [region], or -1. */
        fun atRegion(region: Int): Int = stops.indexOfFirst { stop -> stop.region == region }
        assertTrue(
            "the trigger, Open pill, track list and deck come in that order: " +
                "${stops.map { stop -> stop.region to stop.words }}",
            at(headerNames[0]) in 0 until at(headerNames[1]) &&
                at(headerNames[1]) < atRegion(1) && atRegion(1) < atRegion(2),
        )
        val headerWords = stops.filter { stop -> stop.region == 0 || stop.region == 3 }.map { stop -> stop.words }
        for (name in headerNames) {
            assertTrue(
                "the header control $name is a stop: $headerWords",
                headerWords.any { words -> words.contains(name) },
            )
        }
        assertTrue(
            "the track list is a stop: ${stops.map { stop -> stop.words }}",
            stops.any { stop -> stop.region == 1 },
        )
        assertTrue(
            "the deck is a stop: ${stops.map { stop -> stop.words }}",
            stops.any { stop -> stop.region == 2 },
        )
    }

    /** With animator animations switched off the trigger still toggles the picker at once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHeaderStillOpensThePickerWithReducedMotion() {
        /** Application context that holds the global animation scales. */
        val context: Context = ApplicationProvider.getApplicationContext()
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        showPlayerHost()
        /** Spoken name of the folder trigger. */
        val triggerSpoken: String = folderTriggerContentDescription(FOLDER_NAME)
        /** The folder trigger node. */
        val trigger = composeTestRule.onNodeWithContentDescription(triggerSpoken)
        trigger.performClick()
        composeTestRule.waitForIdle()
        trigger.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Expanded"))
    }

    /** The unfolded pane title follows the saved pane-title text size while the header stands. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED_QUALIFIERS)
    fun theUnfoldedPaneTitleFollowsTheSavedTextSize() {
        /** Text sizes in force, changed while the header stands. */
        val sizes = mutableStateOf(TextSizes.Default)
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                    LocalAppTextSizes provides sizes.value,
                ) {
                    Box(modifier = Modifier.fillMaxWidth()) {
                        unfoldedTrackHeader(folderTitle = FOLDER_NAME, onSettings = { }, onSearch = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Height in dp of the pane title at the default size. */
        val defaultHeight: Float = composeTestRule
            .onNode(hasContentDescription(FOLDER_NAME), useUnmergedTree = true)
            .getUnclippedBoundsInRoot().height.value
        composeTestRule.runOnIdle {
            sizes.value = TextSizes.Default.with(TextSizeElement.PANE_TITLE, MAXIMUM_SP)
        }
        composeTestRule.waitForIdle()
        /** Height in dp of the pane title at the larger saved size. */
        val largerHeight: Float = composeTestRule
            .onNode(hasContentDescription(FOLDER_NAME), useUnmergedTree = true)
            .getUnclippedBoundsInRoot().height.value
        assertTrue(
            "the pane title height $largerHeight dp at $MAXIMUM_SP sp is not larger than $defaultHeight dp " +
                "at its default",
            largerHeight > defaultHeight,
        )
    }

    /** The unfolded right pane header keeps no empty heading while no folder is named. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED_QUALIFIERS)
    fun theUnfoldedTrackHeaderKeepsNoEmptyHeading() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.fillMaxSize()) {
                        unfoldedTrackHeader(folderTitle = "", onSettings = { }, onSearch = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Heading nodes in the whole screen. */
        val headings = composeTestRule
            .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading), useUnmergedTree = true)
            .fetchSemanticsNodes()
        assertEquals("headings drawn for an empty folder title", 0, headings.size)
        composeTestRule.onAllNodesWithText("", useUnmergedTree = true).fetchSemanticsNodes().let { nodes ->
            assertEquals("empty texts drawn", 0, nodes.size)
        }
        assertEquals(
            "Search and Settings are still drawn",
            2,
            composeTestRule.onAllNodes(hasClickAction()).fetchSemanticsNodes().size,
        )
    }

    /** Returns the drawn characters of the text tagged [tag], as a listener's eyes meet them. */
    private fun drawnText(tag: String): String {
        /** The drawn text node under its written Slint id. */
        val node: SemanticsNode = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
        /** Results the node's layout action fills. */
        val results: MutableList<TextLayoutResult> = mutableListOf()
        composeTestRule.runOnIdle {
            node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(results)
        }
        assertEquals("one layout result for $tag", 1, results.size)
        return results.single().layoutInput.text.text
    }

    /** D226: a long cover title at a narrow width ends in its own last letters, and the trigger speaks it whole. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongCoverTitleIsCutInTheMiddleAndSpokenWhole() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.requiredWidth(NARROW_COVER_DP.dp)) {
                        coverTopRow(
                            folderTitle = LONG_FOLDER_NAME,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** The drawn cover title. */
        val drawn: String = drawnText("title")
        assertTrue(
            "the cover title shows the name's start, a middle cut and its last letters: $drawn",
            drawn.startsWith("Aster") && drawn.contains(MIDDLE_ELLIPSIS) && drawn.endsWith("home"),
        )
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(LONG_FOLDER_NAME))
            .assertExists()
        composeTestRule.onNodeWithContentDescription(OPEN_ACTION_SPOKEN).assertExists()
    }

    /** D226: the Open action reads Open folder, then Open, then its picture alone, as the room gets less. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theOpenActionTakesItsThreeFormsAsTheRoomShrinks() {
        /** Widths from wide to narrow, one per form. */
        val widths: List<Int> = listOf(WIDE_COVER_DP, MIDDLE_COVER_DP, NARROW_COVER_DP)
        /** Width of the cover stage, changed while the header stands. */
        val widthDp = mutableStateOf(widths.first())
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.requiredWidth(widthDp.value.dp)) {
                        coverTopRow(
                            folderTitle = MIDDLE_FOLDER_NAME,
                            pickerOpen = false,
                            onToggleFolderPicker = { },
                            onOpen = { },
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Width of the Open action's target at each width, wide to narrow. */
        val pillWidths: MutableList<Float> = mutableListOf()
        for (target: Int in widths) {
            composeTestRule.runOnIdle { widthDp.value = target }
            composeTestRule.waitForIdle()
            pillWidths.add(placedBounds(OPEN_ACTION_SPOKEN).width)
        }
        /** The full label's width, the widest of the three forms. */
        val fullWidth: Float = pillWidths.first()
        assertTrue(
            "the Open action narrows in two steps as the room shrinks: $pillWidths",
            fullWidth > pillWidths[1] && pillWidths[1] > MIN_TARGET_DP &&
                kotlin.math.abs(pillWidths[2] - MIN_TARGET_DP) <= EDGE_SLACK_DP,
        )
        composeTestRule.onNodeWithContentDescription(OPEN_ACTION_SPOKEN).assertExists()
    }

    /** D226: the unfolded track heading is cut in the middle drawn, and spoken whole. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUnfoldedTrackHeadingIsCutInTheMiddleAndSpokenWhole() {
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(density = 1f, fontScale = 1f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(modifier = Modifier.requiredWidth(NARROW_COVER_DP.dp)) {
                        unfoldedTrackHeader(
                            folderTitle = LONG_FOLDER_NAME,
                            onSettings = { },
                            onSearch = { },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Heading node of the unfolded track header. */
        val headings = composeTestRule
            .onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading), useUnmergedTree = true)
            .fetchSemanticsNodes()
        assertEquals("one heading", 1, headings.size)
        /** The heading's drawn text. */
        val drawn: String = drawnText("pane-title")
        assertTrue(
            "the heading ends in the name's last letters around a middle cut: $drawn",
            drawn.startsWith("Aster") && drawn.contains(MIDDLE_ELLIPSIS) && drawn.endsWith("home"),
        )
        /** The heading's spoken name. */
        val spoken: List<String> = headings.single().config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
        assertTrue(
            "the heading speaks the whole folder name: $spoken",
            spoken.contains(LONG_FOLDER_NAME),
        )
    }
}
