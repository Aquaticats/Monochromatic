// Android accessibility-node checks for the four play orders: the place each radio button tells TalkBack, in every
// arrangement of the control.

// What:     `package ...wiring` places this Robolectric Compose test beside the other voice and screen-reader cases.
// Why:      It reuses the fixtures and the accessibility-node walk of this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Spoken name of each play order, in the order TalkBack reads them. */
private val PLAY_ORDER_LABELS: List<String> = listOf(
    "Repeat track",
    "Play in order",
    "Shuffle Album One",
    "Shuffle all folders",
)

/** The one play order marked selected by the deck snapshot under test. */
private const val SELECTED_LABEL: String = "Play in order"

/** Class name Android gives a node whose Compose role is a radio button. */
private const val RADIO_BUTTON_CLASS: String = "android.widget.RadioButton"

/** Shift of a virtual-child id inside Android's packed child id. */
private const val VIRTUAL_CHILD_ID_SHIFT: Int = Long.SIZE_BITS - Int.SIZE_BITS

/** Hidden method that returns the packed child id of an Android accessibility node. */
private const val CHILD_ID_METHOD: String = "getChildId"

/** Width of the rendered deck that leaves room for all four segments in one row. */
private val ONE_ROW_WIDTH_DP: Dp = 600.dp

/** Window qualifiers wide enough for an unfolded pane whose deck is [ONE_ROW_WIDTH_DP] wide, at 1 px per dp. */
private const val ONE_ROW_QUALIFIER: String = "w1200dp-h891dp-mdpi"

/** Window qualifiers of a folded window whose deck is [FOUR_ROW_WIDTH_DP] wide, at 1 px per dp. */
private const val FOUR_ROW_QUALIFIER: String = "w220dp-h891dp-mdpi"

/** Window qualifiers of a folded reporting phone whose deck is [NARROW_PHONE_WIDTH_DP] wide, at 1 px per dp. */
private const val NARROW_PHONE_QUALIFIER: String = "w320dp-h891dp-mdpi"

/** Width of the rendered deck at the reporting phone's width, where the four segments stand in two rows of two. */
private val TWO_ROW_WIDTH_DP: Dp = 411.dp

/** Width of the rendered deck whose mode control is too narrow for two segments in a row. */
private val FOUR_ROW_WIDTH_DP: Dp = 220.dp

/** Width of the reporting phone at 100 percent text, where the old drawing took two rows and the shared one took four. */
private val NARROW_PHONE_WIDTH_DP: Dp = 320.dp

/** Invented folder names the narrow-phone case browses through, from D1's reference name to a long one. */
private val BROWSED_FOLDERS: List<String> = listOf(
    "Camellia",
    "Aster Vale",
    "ExtraordinarilyLongDirectory",
)

/** Shows the real player host with a deck [deckWidthDp] wide and returns the Compose view Android gives nodes for. */
private fun showDeck(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    deckWidthDp: Dp,
): View {
    /** Width of the window whose pane carries a deck of the asked width; 600 dp and wider unfold into two panes. */
    val windowWidthDp: Dp = if (deckWidthDp >= ONE_ROW_WIDTH_DP) deckWidthDp * 2 else deckWidthDp
    /** Engine double that reports the deck's song. */
    val engine = ReportingAudioEngine()
    /** Controller over the engine, with its song in the folder Album One. */
    val controller = PlayerController(engine)
    controller.openLibrary(
        listOf(
            Track(uri = "content://invented/play-order/0", displayPath = "Album One/Title.mp3"),
            Track(uri = "content://invented/play-order/1", displayPath = "Album One/Other.mp3"),
            Track(uri = "content://invented/play-order/elsewhere", displayPath = "Elsewhere/Dummy.mp3"),
        ),
    )
    controller.selectIndex(0)
    engine.durationSecValue = 12.0
    engine.positionSecValue = 0.0
    rule.setContent {
        playerTheme {
            Box(modifier = Modifier.requiredSize(width = windowWidthDp, height = 891.dp)) {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
    }
    rule.waitForIdle()
    /** Root semantics node of the rendered window. */
    val root = rule.onRoot().fetchSemanticsNode()
    return (root.root as ViewRootForTest).view
}

/**
 * Counts the rows the four drawn play-order segments named by [labels] stand in,
 * by the vertical gap between their centers.
 */
private fun drawnRowCount(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    labels: List<String>,
): Int {
    /** Sorted vertical centers of the four drawn segments, which count the rows they stand in. */
    val centers: List<Float> = labels.map { label ->
        /** Placed nodes with this name, leaving out the hidden probe measurements SubcomposeLayout keeps. */
        val placed = rule.onAllNodesWithContentDescription(label).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced }
        assertEquals("one drawn segment speaks $label", 1, placed.size)
        placed.single().boundsInRoot.center.y
    }.sorted()
    /** Vertical distance in pixels beyond which two segment centers stand in different rows. */
    val tolerancePx: Float = with(rule.density) { 24.dp.toPx() }
    /** Rows counted by a gap larger than [tolerancePx] between neighbouring centers. */
    var countedRows: Int = 1
    /** Last center seen, to compare the next segment with. */
    var lastCenter: Float = centers.first()
    for (center in centers.drop(1)) {
        if (center - lastCenter > tolerancePx) {
            countedRows++
        }
        lastCenter = center
    }
    return countedRows
}

/** Returns the virtual ids Android lists as the children of [info], in the order it lists them. */
private fun virtualChildIds(info: AccessibilityNodeInfo): List<Int> =
    (0 until info.childCount).map { index ->
        /** Packed child id Android keeps for this child at [index]. */
        val packed: Long = info.javaClass
            .getMethod(CHILD_ID_METHOD, Integer.TYPE)
            .invoke(info, index) as Long
        (packed ushr VIRTUAL_CHILD_ID_SHIFT).toInt()
    }

/** Returns the one node Android gives TalkBack as the four play orders' collection. */
private fun collectionRootOf(tree: List<TalkBackNode>): TalkBackNode {
    /** Nodes carrying collection information, which the mode control gives to its one group. */
    val collections: List<TalkBackNode> = tree.filter { node -> node.info.collectionInfo != null }
    assertEquals("the deck has one play-order collection", 1, collections.size)
    return collections.single()
}

/** Returns the nodes Android lists below [root], in the order it lists them. */
private fun descendantsOf(root: TalkBackNode, byId: Map<Int, TalkBackNode>): List<TalkBackNode> {
    /** Nodes found below [root] so far. */
    val found: MutableList<TalkBackNode> = mutableListOf()
    /** Virtual ids still to visit. */
    val pending: ArrayDeque<Int> = ArrayDeque(virtualChildIds(root.info))
    while (pending.isNotEmpty()) {
        /** Virtual id of the next child to read. */
        val id: Int = pending.removeFirst()
        /** Node Android gives for [id]. */
        val child: TalkBackNode = byId[id] ?: continue
        found += child
        pending.addAll(virtualChildIds(child.info))
    }
    return found
}

/** The one-based place and total items TalkBack speaks for [node], mirroring its collection-state source. */
// Built the way TalkBack's own source computes the position it speaks: CollectionState.getListItemState in
// utils/src/main/java/com/google/android/accessibility/utils/monitor/CollectionState.java reads the row or column
// index by the collection's alignment, and CollectionStateFeedbackUtils.getCollectionListItemPositionDescription in
// talkback/src/main/java/com/google/android/accessibility/talkback/compositor/CollectionStateFeedbackUtils.java
// prints that index plus one out of the collection's count on that axis.
private fun spokenPlaceOf(collectionRoot: TalkBackNode, node: TalkBackNode): Pair<Int, Int>? {
    /** Collection counts that TalkBack reads from the collection root, a sibling of the node's own counts. */
    val collection: AccessibilityNodeInfo.CollectionInfo =
        requireNotNull(collectionRoot.info.collectionInfo) { "the collection root has no collection info" }
    /** The item's own indices and spans inside that collection. */
    val item: AccessibilityNodeInfo.CollectionItemInfo =
        requireNotNull(node.info.collectionItemInfo) { "the radio button has no collection item info" }
    /** True when TalkBack treats the collection as vertical, as its alignment helper decides. */
    val vertical: Boolean = collection.rowCount >= collection.columnCount
    /** Row index TalkBack uses, or -1 when the item spans the collection's whole row count. */
    val rowIndex: Int = if (item.rowSpan == collection.rowCount) -1 else item.rowIndex
    /** Column index TalkBack uses, or -1 when the item spans the collection's whole column count. */
    val columnIndex: Int = if (item.columnSpan == collection.columnCount) -1 else item.columnIndex
    if (vertical) {
        if (rowIndex >= 0 && collection.rowCount > 1 && collection.columnCount != -1) {
            return (rowIndex + 1) to collection.rowCount
        }
        return null
    }
    if (columnIndex >= 0 && collection.columnCount > 1 && collection.rowCount != -1) {
        return (columnIndex + 1) to collection.columnCount
    }
    return null
}

/** The wrapper test class for the four play orders' Android accessibility nodes. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class PlayOrderPlacesWiringTest {
    /** Compose test rule that hosts each case's window. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        /** Application context whose saved template the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Checks the four play orders' Android nodes at one deck width, where they stand in [rows] rows. */
    private fun checkPlaces(widthDp: Dp, rows: Int) {
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(composeTestRule, widthDp)
        /** Rows the four drawn play-order segments stand in. */
        val countedRows: Int = drawnRowCount(composeTestRule, PLAY_ORDER_LABELS)
        assertEquals("the four play orders stand in $rows rows", rows, countedRows)
        /** All nodes Android gives TalkBack at this arrangement. */
        val allTree: List<TalkBackNode> = talkBackNodes(view)
        /** Nodes by their Android virtual id, so child lists can be followed in Android's own order. */
        val byId: Map<Int, TalkBackNode> = allTree.associateBy { node -> node.id }
        /** Placed Compose bounds of each drawn play-order segment. */
        val placedBounds: Map<String, androidx.compose.ui.geometry.Rect> = PLAY_ORDER_LABELS.associateWith { label ->
            composeTestRule.onAllNodesWithContentDescription(label).fetchSemanticsNodes()
                .single { node -> node.layoutInfo.isPlaced }.boundsInRoot
        }
        /** Collection roots whose four radio nodes stand where the placed Compose segments do. */
        val collections: List<TalkBackNode> = allTree.filter { node -> node.info.collectionInfo != null }
        /** The one collection drawn on the screen. */
        val collectionRoot: TalkBackNode = collections.firstOrNull { root ->
            val segments = descendantsOf(root, byId).filter { node -> node.info.contentDescription?.toString() in PLAY_ORDER_LABELS }
            segments.size == PLAY_ORDER_LABELS.size && segments.all { segment ->
                val rect = android.graphics.Rect()
                segment.info.getBoundsInScreen(rect)
                val placed = placedBounds.getValue(segment.info.contentDescription.toString())
                kotlin.math.abs(rect.centerX() - placed.center.x) <= 8 && kotlin.math.abs(rect.centerY() - placed.center.y) <= 8
            }
        } ?: collectionRootOf(allTree)
        /** Nodes of the one visible deck collection. */
        val tree: List<TalkBackNode> = listOf(collectionRoot) + descendantsOf(collectionRoot, byId)
        /** The four play-order nodes under the collection, in the order Android lists them. */
        val orderedSegments: List<TalkBackNode> = descendantsOf(collectionRoot, byId).filter { node ->
            node.info.contentDescription?.toString() in PLAY_ORDER_LABELS
        }
        assertEquals("the collection holds the four play orders", PLAY_ORDER_LABELS.size, orderedSegments.size)
        /** The name TalkBack reads for each segment, taken from the node Android gives for the name. */
        val segmentNames: List<String?> = orderedSegments.map { segment ->
            segment.info.contentDescription?.toString()
        }
        assertEquals(
            "the four play orders are read in their own order",
            PLAY_ORDER_LABELS,
            segmentNames,
        )
        /** Index in the reading order of the one selected play order. */
        val selectedIndex: Int = PLAY_ORDER_LABELS.indexOf(SELECTED_LABEL)
        /** The spoken place and total of each play order, in reading order. */
        val places: List<Pair<Int, Int>?> = orderedSegments.mapIndexed { index, segment ->
            /** Spoken name of this segment. */
            val label: String = PLAY_ORDER_LABELS[index]
            assertEquals(
                "one node in the whole tree speaks $label",
                1,
                tree.count { node -> node.info.contentDescription?.toString() == label },
            )
            assertTrue(
                "$label reads as a radio button",
                segment.info.className?.toString() == RADIO_BUTTON_CLASS ||
                    descendantsOf(segment, byId).any { node ->
                        node.info.className?.toString() == RADIO_BUTTON_CLASS
                    },
            )
            assertEquals(
                "$label shows its selected state",
                // Compose 1.13.1 words the state description from its own `selected` and `not_selected` strings
                // (androidx/compose/ui/platform/AndroidComposeViewAccessibilityDelegateCompat.android.kt, the
                // Selected block; res/values/values.xml in ui-android-1.13.1.aar).
                if (index == selectedIndex) "Selected" else "Not selected",
                segment.info.stateDescription?.toString(),
            )
            spokenPlaceOf(collectionRoot, segment)
        }
        assertEquals(
            "every play order tells its place of four",
            PLAY_ORDER_LABELS.indices.map { index -> (index + 1) to PLAY_ORDER_LABELS.size },
            places,
        )
    }

    /** All four play orders tell places 1 to 4 of 4 when they stand in one row. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = ONE_ROW_QUALIFIER)
    fun theFourPlayOrdersTellTheirPlacesInOneRow() {
        checkPlaces(ONE_ROW_WIDTH_DP, 1)
    }

    /** All four play orders tell places 1 to 4 of 4 when they stand in two rows of two. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFourPlayOrdersTellTheirPlacesInTwoRows() {
        checkPlaces(TWO_ROW_WIDTH_DP, 2)
    }

    /** All four play orders tell places 1 to 4 of 4 when they stand one per row. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = FOUR_ROW_QUALIFIER)
    fun theFourPlayOrdersTellTheirPlacesInFourRows() {
        checkPlaces(FOUR_ROW_WIDTH_DP, 4)
    }

    /**
     * D1 and D18:
     * at the reporting phone's narrow width and 100 percent text,
     * the complete labels at the Camellia width do not fit a cell,
     * so the four segments take four rows for every folder name,
     * and a wider name is cut inside its cell instead of moving the control to another arrangement.
     */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = NARROW_PHONE_QUALIFIER)
    fun theNarrowPhoneKeepsFourRowsWhateverTheFolderIsCalled() {
        /** Controller whose library the case reopens for each folder name. */
        val engine = ReportingAudioEngine()
        /** Controller over the fake engine. */
        val controller = PlayerController(engine)
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/play-order/narrow/play", displayPath = "${BROWSED_FOLDERS.first()}/Title.mp3"),
                Track(uri = "content://invented/play-order/narrow/other", displayPath = "Elsewhere/Dummy.mp3"),
            ),
        )
        controller.selectIndex(0)
        engine.durationSecValue = 12.0
        engine.positionSecValue = 0.0
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.requiredSize(width = NARROW_PHONE_WIDTH_DP, height = 891.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        for (name in BROWSED_FOLDERS) {
            composeTestRule.runOnIdle {
                controller.openLibrary(
                    listOf(
                        Track(uri = "content://invented/play-order/narrow/play", displayPath = "$name/Title.mp3"),
                        Track(uri = "content://invented/play-order/narrow/other", displayPath = "Elsewhere/Dummy.mp3"),
                    ),
                )
                controller.selectIndex(0)
            }
            composeTestRule.waitForIdle()
            /** Spoken names of the four segments for this folder name, in control order. */
            val labels: List<String> = listOf(
                "Repeat track",
                "Play in order",
                "Shuffle $name",
                "Shuffle all folders",
            )
            assertEquals(
                "$NARROW_PHONE_WIDTH_DP at 100 percent text with folder $name stays in four rows",
                4,
                drawnRowCount(composeTestRule, labels),
            )
        }
    }
}
