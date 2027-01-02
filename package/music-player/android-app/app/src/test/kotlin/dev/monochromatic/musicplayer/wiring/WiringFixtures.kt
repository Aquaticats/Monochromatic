// Invented data and bounds shared by the Compose wiring tests, which render the real track list pane and player host
// under Robolectric. Nothing here comes from a real library: every title, folder and index is made up.

// What:     `package ...wiring` places the Robolectric Compose tests beside the other test packages of the app.
// Why:      The fixtures use only public and `internal` members of the app module, which its tests may reach.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.CURRENT_TRACK_STATE_DESCRIPTION
import dev.monochromatic.musicplayer.FOLDER_PICKER_TAG
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.PageEntry
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import java.util.concurrent.CopyOnWriteArrayList
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.rules.TestRule
import org.junit.runners.model.Statement

// What:     `internal const val WAIT_LIMIT_MS: Long = 10_000` is the longest wall-clock wait of one condition.
// Why:      A mutant that stops a scroll or a marker from ever happening must fail the wait, not hang the Gradle run.
//
// In TS you'd write (pseudocode):
// ```ts
// const WAIT_LIMIT_MS = 10_000;
// ```
/** Longest wall-clock wait, in milliseconds, for one condition of a wiring test. */
internal const val WAIT_LIMIT_MS: Long = 10_000

/** Qualifiers of the folded cover in light: 411 dp wide, 3 px per dp. */
internal const val COVER_LIGHT: String = "w411dp-h891dp-xxhdpi"

/** Qualifiers of the folded cover in dark. */
internal const val COVER_DARK: String = "w411dp-h891dp-night-xxhdpi"

/** Qualifiers of the unfolded inner panel, where Settings shows two panes. */
internal const val INNER_PANEL: String = "w851dp-h700dp-xxhdpi"

/** Pixels per dp of the xxhdpi qualifiers. */
internal const val PIXELS_PER_DP: Float = 3f

/** Spoken label of the top bar's Settings button. */
internal const val SETTINGS_BUTTON_LABEL: String = "Settings"

/** Height in dp of a one-line Settings row. */
internal const val ROW_HEIGHT_DP: Float = 72f

/** Tolerance in dp of a measured row-height comparison. */
internal const val ROW_HEIGHT_SLACK_DP: Float = 0.5f

/** Tolerance in dp of a measured page edge comparison. */
internal const val PAGE_EDGE_SLACK_DP: Float = 1f

/** Start edge of [bounds] in [direction], in dp, so a mirrored page is compared at its reading start. */
internal fun startEdge(bounds: DpRect, direction: LayoutDirection): Float =
    if (direction == LayoutDirection.Rtl) bounds.right.value else bounds.left.value

// What:     `internal const val CASE_LIMIT_MS: Long = 90_000` is the longest run of one whole test case.
// Why:      Robolectric runs a timed test on its own main thread and interrupts it when the limit passes, so a stuck
//           frame loop becomes a failure of that one case.
//
// In TS you'd write (pseudocode):
// ```ts
// const CASE_LIMIT_MS = 90_000;
// ```
/** Longest run, in milliseconds, of one test case, passed as the `timeout` of its `@Test`. */
internal const val CASE_LIMIT_MS: Long = 90_000

// What:     `internal const val FIRST_LIBRARY_INDEX: Int = 1000` is the library index of the first invented track.
// Why:      A position in the list and a library index are different numbers in the app. Offsetting the index keeps a
//           wiring mistake that passes one for the other from reaching the right row by luck.
//
// In TS you'd write (pseudocode):
// ```ts
// const FIRST_LIBRARY_INDEX = 1000;
// ```
/** Library index of the invented track at position zero of a page; later tracks count up from it. */
internal const val FIRST_LIBRARY_INDEX: Int = 1000

// What:     `internal fun titleOf(track: Int): String` names the invented track with the given number.
// Why:      Zero-padded numbers keep every title unique as a whole, so a test finds one row by its exact text.
//
// In TS you'd write (pseudocode):
// ```ts
// const titleOf = (track: number): string => `Track ${String(track).padStart(2, "0")}`;
// ```
/** Title of the invented track with the given number, such as `Track 07`. */
internal fun titleOf(track: Int): String = "Track " + track.toString().padStart(2, '0')

// What:     `internal fun currentTrackRowState()` matches a node whose state description names the current track.
// Why:      D40 puts `Current track` on the current row's state, and the wiring cases find the current row by that
//           state rather than by the removed selected property.
//
// In TS you'd write (pseudocode):
// ```ts
// const currentTrackRowState = () => matcher("stateDescription", "Current track");
// ```
/** Matches the track row that tells a screen reader it is the current track. */
internal fun currentTrackRowState(): SemanticsMatcher =
    SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, CURRENT_TRACK_STATE_DESCRIPTION)

// What:     `internal fun hasNoStateDescription()` matches a node that publishes no state description.
// Why:      Rows other than the current one say no state at all, so a case can tell an ordinary row from the current
//           row without the removed selected property.
//
// In TS you'd write (pseudocode):
// ```ts
// const hasNoStateDescription = () => matcher((node) => !("stateDescription" in node));
// ```
/** Matches a node with no state description. */
internal fun hasNoStateDescription(): SemanticsMatcher =
    SemanticsMatcher("has no state description") { node ->
        !node.config.contains(SemanticsProperties.StateDescription)
    }

/** Matches a node inside the app's track list, so the transport deck's copy of a title is never read as a row. */
internal fun inTrackList(): SemanticsMatcher = hasAnyAncestor(hasTestTag(TRACK_LIST_TAG))

/** Matches the row whose one spoken name contains [title]. */
internal fun rowNamed(title: String): SemanticsMatcher = rowTitled(title)

/** Matches the row whose one spoken name or heading text is [title] or starts with [title] and its second line. */
internal fun rowTitled(title: String): SemanticsMatcher = SemanticsMatcher("row named $title") { node ->
    val names: List<String> = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
        node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { part -> part.text }
    names.any { name -> name == title || name.startsWith("$title, ") }
} and inTrackList()

/** Matches a node in the track list whose spoken name or drawn text contains [text]. */
internal fun rowNameHolds(text: String): SemanticsMatcher = SemanticsMatcher("row name holds $text") { node ->
    val names: List<String> = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
        node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { part -> part.text }
    names.any { name -> name.contains(text) }
} and inTrackList()

/** Names the folder names area carries: the app's own picker, and the picker of each form of the generated window. */
internal val FOLDER_PICKER_TAGS: List<String> = listOf(FOLDER_PICKER_TAG, "folder-picker-folded", "folder-picker-unfolded")

/** Names the player panel carries: the app's own, and each place where the generated window stands it. */
internal val DECK_TAGS: List<String> = listOf(TRANSPORT_DECK_TAG, "deck", "side-deck", "card-deck")

/** Matches a node that carries one of [tags], whichever frame drew it. */
internal fun hasOneTagOf(tags: List<String>): SemanticsMatcher =
    tags.map { tag -> hasTestTag(tag) }.reduce { first, next -> first or next }

// What:     `fun ComposeContentTestRule.firstOnScreen(matcher)` adds a function to the test rule. `isPlaced` is true for a
//           node the layout gave a place, and false for one that stays composed without being on the screen.
// Why:      The generated window keeps the player's own rows composed while another page covers them, so a case that
//           looks for a row by its name has to take the one a person can reach.
//
// In TS you'd write (pseudocode):
// ```ts
// function firstOnScreen(rule: Rule, matches: (node: Node) => boolean): Node | undefined { return rule.all(matches).find((node) => node.isPlaced); }
// ```
/** Returns the first node for [matcher] that has a place on the screen, or null while there is none. */
internal fun ComposeContentTestRule.firstOnScreen(matcher: SemanticsMatcher): SemanticsNodeInteraction? {
    /** Every node that matches, on the screen or not. */
    val all = onAllNodes(matcher)
    /** Place of the first one the layout placed, or -1. */
    val index: Int = all.fetchSemanticsNodes().indexOfFirst { node -> node.layoutInfo.isPlaced }
    return if (index < 0) null else all[index]
}

/** Count of rows in the track list whose one spoken name is [title] or starts with it and its second line. */
internal fun ComposeContentTestRule.rowsTitled(title: String): Int =
    onAllNodes(rowTitled(title), useUnmergedTree = true).fetchSemanticsNodes().size

/** Count of rows in the track list whose one spoken name or drawn text contains [text]. */
internal fun ComposeContentTestRule.rowsNamed(text: String): Int =
    onAllNodes(rowNameHolds(text), useUnmergedTree = true).fetchSemanticsNodes().size

/** Returns the drawn text node with [tag] in the track list, inside the row whose spoken name holds [rowName] when given. */
internal fun ComposeContentTestRule.drawnTextNode(tag: String, rowName: String? = null): SemanticsNode {
    /** Matcher for the drawn text node under its row or anywhere in the list. */
    val matcher: SemanticsMatcher = if (rowName == null) {
        hasTestTag(tag) and inTrackList()
    } else {
        hasTestTag(tag) and hasAnyAncestor(hasContentDescription(rowName, substring = true))
    }
    return onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
}

/** Returns the unclipped bounds in dp of a drawn node. */
internal fun ComposeContentTestRule.boundsInDp(node: SemanticsNode): DpRect {
    /** Bounds of the node in root pixels. */
    val rect = node.boundsInRoot
    return with(density) { DpRect(rect.left.toDp(), rect.top.toDp(), rect.right.toDp(), rect.bottom.toDp()) }
}

/** Returns the measured layout of the drawn text node with [tag] under [rowName], or anywhere in the list. */
internal fun ComposeContentTestRule.drawnTextLayout(tag: String, rowName: String? = null): TextLayoutResult {
    /** The drawn text node whose layout the case reads. */
    val node: SemanticsNode = drawnTextNode(tag = tag, rowName = rowName)
    /** Results the node's layout action fills. */
    val results: MutableList<TextLayoutResult> = mutableListOf()
    /** The node's layout action, which every generated measured text reports. */
    val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        ?: error("drawn text $tag has no text layout result")
    check(action.invoke(results))
    return results.single()
}

/** Invented tracks of one folder, `Alpha/Track NN.mp3`, with content URIs that name nothing real. */
internal fun alpha(count: Int): List<Track> = (0 until count).map { track ->
    Track(uri = "content://invented/alpha/$track", displayPath = "Alpha/${titleOf(track)}.mp3")
}

/** Fails unless [rowHeight] is the 72 dp height of a one-line Settings row. */
internal fun assertOneLineRowHeight(rowHeight: Float) {
    assertEquals("one line each keeps the ${ROW_HEIGHT_DP.toInt()} dp row", ROW_HEIGHT_DP, rowHeight, ROW_HEIGHT_SLACK_DP)
}

/** Opens the Settings page from the top bar and waits for the frames its click causes. */
internal fun ComposeContentTestRule.openSettings() {
    onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).performClick()
    waitForIdle()
}

/** Fails unless [node] is drawn whole inside every clipping ancestor, as a listener's last row must after scrolling. */
internal fun assertWholeInView(node: SemanticsNodeInteraction) {
    // Device pixels per logical pixel for comparing the drawn bounds with the written bounds.
    val density = node.fetchSemanticsNode().layoutInfo.density.density
    // Bounds clipped by the scroll viewport and every other clipping ancestor.
    val drawn = node.fetchSemanticsNode().boundsInRoot
    // Bounds the row would have with nothing cut away, in dp.
    val whole = node.getUnclippedBoundsInRoot()
    assertTrue(
        "the whole row is in view: drawn $drawn, whole $whole",
        drawn.width >= (whole.right - whole.left).value * density - density &&
            drawn.height >= (whole.bottom - whole.top).value * density - density &&
            drawn.width > 0f && drawn.height > 0f,
    )
}

/** Switches the composition to keyboard input, where the ring shows. */
internal fun ComposeContentTestRule.useKeyboard(inputModes: InputModeManager) {
    runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
    waitForIdle()
}

/** Moves the ring onto the list with Alt+2, then onto a row with Down, and presses Enter [times] times. */
internal fun ComposeContentTestRule.enterOnTheRingedRow(times: Int) {
    onRoot().performKeyInput {
        keyDown(Key.AltLeft)
        pressKey(Key.Two)
        keyUp(Key.AltLeft)
        pressKey(Key.DirectionDown)
    }
    waitForIdle()
    repeat(times) {
        onRoot().performKeyInput { pressKey(Key.Enter) }
        waitForIdle()
    }
}

// What:     `internal fun libraryIndexOf(track: Int): Int` gives the library index of the invented track.
// Why:      The pane and the host name the playing track by library index, never by list position.
//
// In TS you'd write (pseudocode):
// ```ts
// const libraryIndexOf = (track: number): number => FIRST_LIBRARY_INDEX + track;
// ```
/** Library index of the invented track with the given number. */
internal fun libraryIndexOf(track: Int): Int = FIRST_LIBRARY_INDEX + track

// What:     `internal fun trackEntry(track: Int, flaggedCurrent: Boolean): TrackListEntry` builds one invented row.
// Why:      The host builds its rows with no playing track, so rows start unflagged; a case may flag one on purpose to
//           show that the flag a row arrives with never decides what is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// const trackEntry = (track: number, flaggedCurrent = false): TrackListEntry =>
//   ({ kind: "row", row: { indexInLibrary: libraryIndexOf(track), title: titleOf(track), supportingLine: null, isCurrent: flaggedCurrent } });
// ```
/** One row entry for the invented track with the given number, unflagged unless [flaggedCurrent] is set. */
internal fun trackEntry(track: Int, flaggedCurrent: Boolean = false): TrackListEntry = TrackListEntry.RowEntry(
    TrackRowModel(
        indexInLibrary = libraryIndexOf(track),
        title = titleOf(track),
        supportingLine = null,
        isCurrent = flaggedCurrent,
    ),
)

// What:     `internal fun flatPage(count: Int): List<TrackListEntry>` builds a page of rows with no subfolders.
// Why:      A page longer than the screen is the smallest page on which "where the list scrolled to" can be seen.
//
// In TS you'd write (pseudocode):
// ```ts
// const flatPage = (count: number): TrackListEntry[] => range(count).map((t) => trackEntry(t));
// ```
/** A page of [count] invented rows, numbered from zero, with no subfolder headers. */
internal fun flatPage(count: Int): List<TrackListEntry> = (0 until count).map { track -> trackEntry(track) }

// What:     `internal fun foldedPage(): List<TrackListEntry>` builds a page with two subfolder headers.
// Why:      The folder reveal scrolls to a header, and a header shifts every later row's position from its number.
//
// In TS you'd write (pseudocode):
// ```ts
// const foldedPage = () => [...rows(0, 20), header("Alpha"), ...rows(20, 40), header("Beta"), ...rows(40, 60)];
// ```
/** Twenty own rows, then the header "Alpha" with twenty rows, then the header "Beta" with twenty rows. */
internal fun foldedPage(): List<TrackListEntry> =
    (0 until 20).map { track -> trackEntry(track) } +
        TrackListEntry.HeaderEntry(name = "Alpha", trackCount = 20) +
        (20 until 40).map { track -> trackEntry(track) } +
        TrackListEntry.HeaderEntry(name = "Beta", trackCount = 20) +
        (40 until 60).map { track -> trackEntry(track) }

// What:     `internal const val HOST_CLEANUP_RULE_ORDER: Int = -2` puts a cleanup rule outside the Compose test rule.
// Why:      JUnit runs a lower order outside a higher one, and the Compose rule keeps its default order of -1.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOST_CLEANUP_RULE_ORDER = -2;
// ```
/** JUnit order of a rule whose cleanup runs after the Compose rule has torn its host down. */
internal const val HOST_CLEANUP_RULE_ORDER: Int = -2

// What:     `internal fun cleanupAfterHostStops(cleanup: () -> Unit): TestRule` wraps a case so [cleanup] runs after
//           the inner Compose rule has disposed the composition.
// Why:      A host's background read can outlive the case method, and restoring its stand-ins before the composition
//           stops lets that read call the native library a host test lacks.
//
// In TS you'd write (pseudocode):
// ```ts
// const cleanupAfterHostStops = (cleanup: () => void) => (base) => {
//   try { base(); } finally { cleanup(); }
// };
// ```
internal fun cleanupAfterHostStops(cleanup: () -> Unit): TestRule = TestRule { base, _ ->
    // What:     `object : Statement() { ... }` is an anonymous statement class whose `evaluate` runs the next statement.
    // Why:      JUnit rules return a Statement whose evaluation brackets the inner test statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { evaluate: () => { try { base.evaluate(); } finally { cleanup(); } } };
    // ```
    object : Statement() {
        override fun evaluate() {
            try {
                base.evaluate()
            } finally {
                cleanup()
            }
        }
    }
}

// What:     `internal fun pageItemsOf(count: Int, folder: String): List<PageEntry>` builds the page the host draws.
// Why:      The host builds its rows from the controller's page entries; their names are display paths that start
//           with the folder, so the folder's own tracks become plain rows.
//
// In TS you'd write (pseudocode):
// ```ts
// const pageItemsOf = (count: number, folder: string) => range(count).map((t) => ({ index: libraryIndexOf(t), name: `${folder}/${titleOf(t)}.mp3` }));
// ```
/** Page entries of [count] invented tracks in [folder], whose display paths are `folder/Track NN.mp3`. */
internal fun pageItemsOf(count: Int, folder: String): List<PageEntry> = (0 until count).map { track ->
    PageEntry(index = libraryIndexOf(track), name = "$folder/${titleOf(track)}.mp3")
}

// What:     `internal class RecordingProvider : ContentProvider()` is a content provider that only records its queries.
// Why:      The measure refresh asks the content resolver about each track's file first; the order of those questions
//           is the order the refresh read the tracks in, which is how a case sees where a pass started.
//
// In TS you'd write (pseudocode):
// ```ts
// class RecordingProvider { queried: string[] = []; query(uri: string) { this.queried.push(uri); return null; } }
// ```
/** Answers every query with no rows and keeps the URIs asked about, in order, for a case to read. */
internal class RecordingProvider : ContentProvider() {
    /** URIs queried so far, appended from the reader threads of the refresh and read from the test thread. */
    val queried: MutableList<String> = CopyOnWriteArrayList()

    /** Reports the provider as ready; it holds nothing to set up. */
    override fun onCreate(): Boolean = true

    /** Records [uri] and answers with no cursor, which the refresh reads as an unknown file. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queried += uri.toString()
        return null
    }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the refresh never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the refresh never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the refresh never makes. */
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}
