// What:     `package dev.monochromatic.musicplayer` places the generated whole window beside the host that calls it.
// Why:      The window is drawn from the desktop's `app_window.slint`; the host keeps every state and hands it over
//           part by part.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.testTagsAsResourceId
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.generated.AppWindow
import dev.monochromatic.musicplayer.generated.AppWindowState
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.generated.support.Prop

// What:     `internal const val COVER_LAYOUT_MAX_WIDTH_DP` is the window width below which the player is one column.
// Why:      A width under 600 dp is a folded or phone-width screen, and 600 dp and wider uses the two-pane layout.
//
// In TS you'd write (pseudocode):
// ```ts
// export const COVER_LAYOUT_MAX_WIDTH_DP = 600;
// ```
/** Width in density-independent pixels below which the folded cover layout is drawn. */
internal const val COVER_LAYOUT_MAX_WIDTH_DP: Float = 600f

// What:     `internal fun isCoverLayout(widthDp)` picks the folded cover layout for narrow widths.
// Why:      The width test is pure, so the threshold is unit-tested without a composition.
//
// In TS you'd write (pseudocode):
// ```ts
// const isCoverLayout = (widthDp: number): boolean => widthDp < 600;
// ```
/**
 * Whether a width in density-independent pixels is narrow enough for the folded cover layout.
 *
 * @param widthDp available width in density-independent pixels.
 * @returns true when the width is below [COVER_LAYOUT_MAX_WIDTH_DP].
 */
internal fun isCoverLayout(widthDp: Float): Boolean = widthDp < COVER_LAYOUT_MAX_WIDTH_DP

// What:     `data class PlayerContentActions(...)` groups the callbacks every part of the window can invoke.
// Why:      One value carries every action, so every part's signature stays short and the host wires each action once.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlayerContentActions = {
//   onToggleFolderPicker: () => void; onSelectFolder: (name: string) => void; onOpen: () => void;
//   onSettings: () => void; onPlay: (index: number) => void; deck: TransportDeckActions;
// };
// ```
/** Callbacks the generated window's player parts invoke when the user acts on it. */
data class PlayerContentActions(
    /** Toggles the folder picker on the folded cover, where the title trigger is tapped. */
    val onToggleFolderPicker: () -> Unit,
    /** Selects the folder with the given name, where a folder name is tapped in the picker. */
    val onSelectFolder: (String) -> Unit,
    /** Opens the system folder chooser, where the Open button is tapped. */
    val onOpen: () -> Unit,
    /** Opens the settings page, where the settings action is tapped. */
    val onSettings: () -> Unit,
    /** Handles a tap on the track row of the given load-order index: selects it, or toggles play if it is current. */
    val onPlay: (Int) -> Unit,
    /** Transport deck callbacks for seek, previous, play or pause, next, and mode selection. */
    val deck: TransportDeckActions,
    /** Opens the Search page, where the Search action is tapped, or null when no Search action is offered. */
    val onSearch: (() -> Unit)? = null,
)

// What:     `internal fun <T> Prop<T>.setIfChanged(next)` writes a generated property only when its value differs.
// Why:      A generated property also counts its writes, so writing an equal value would wake its readers.
//
// In TS you'd write (pseudocode):
// ```ts
// function setIfChanged<T>(prop: Prop<T>, next: T): void { if (prop.value !== next) prop.value = next; }
// ```
/** Writes [next] into this generated property when it differs from the value it holds. */
internal fun <T> Prop<T>.setIfChanged(next: T) {
    if (value != next) {
        value = next
    }
}

// What:     `handToWindow(part) { ... }` runs its block once before the window is drawn for the first time, and then
//           after each drawing of the host. `remember { }` runs its block only the first time, and `SideEffect { }`
//           runs its block when a drawing is done.
// Why:      The first frame of the app then already shows the songs and the folder. Later values go in afterwards: a
//           value written while the window is being drawn can be missed by a part of it that is already done.
// Gotcha:   The block is not watched. A value that changes by itself, such as a text that is still loading, has to be
//           read into a `val` above the call. Read only in the block, its change draws nothing and the window keeps
//           the old one: the Licenses page said "Loading" for good (2027-01-01).
//
// In TS you'd write (pseudocode):
// ```ts
// function useHandToWindow(part: string, write: () => void): void {
//   useState(() => write());
//   useEffect(() => write());
// }
// ```
/**
 * Writes what the window shows, before its first frame and after each change, under [part]'s name for a test count.
 */
@Composable
internal fun handToWindow(part: String, write: () -> Unit) {
    /** The block with its run counted under the part's name while a test measures compositions. */
    val counted: () -> Unit = {
        CompositionTestHook.record("handToWindow:" + part)
        write()
    }
    remember {
        Snapshot.withoutReadObservation(counted)
        true
    }
    SideEffect(counted)
}

// What:     `internal class WholeWindow` holds the generated window's state and the two lists the app draws in it.
// Why:      Each part's file writes into the same window, and the lists need the app's own lazy lists (D214).
//
// In TS you'd write (pseudocode):
// ```ts
// class WholeWindow {
//   folderNames = new FolderNamesHost();
//   trackList = new WholeWindowTrackList();
//   state = new AppWindowState(...);
// }
// ```
/** The generated window and the app-drawn lists inside it, kept as long as the host stands. */
internal class WholeWindow {
    /** What the folder names list, which the app draws, reads and reports. */
    val folderNames: FolderNamesHost = FolderNamesHost(
        initialCells = emptyList(),
        initialFolder = null,
        initialCellKey = null,
    )

    /** What the open page does with a key before the window sees it, or null; true when the key was for the page. */
    var previewKey: ((KeyEvent) -> Boolean)? = null

    /** The song list, which the app draws. */
    val trackList: WholeWindowTrackList = WholeWindowTrackList()

    /** Every property and callback of the generated window. */
    val state: AppWindowState = AppWindowState(
        folderNamesApp = GeneratedFolderNamesApp(folderNames),
        trackListPaneApp = trackList,
    )
}

// What:     `@Composable internal fun wholeWindowDrawing(window, fold)` draws the generated window.
// Why:      The host's answers (font, theme, text curve, fold) go round it once, as round every generated page.
//
// In TS you'd write (pseudocode):
// ```ts
// function WholeWindowDrawing({
//   window, fold }) { return <GeneratedScreenHost fold={fold}><AppWindow state={window.state} /></GeneratedScreenHost>;
// }
// ```
/** Draws [window] over the whole area the system leaves, under the host's answers for [fold]. */
@Composable
internal fun wholeWindowDrawing(
    // The generated window with everything its parts wrote.
    window: WholeWindow,
    // The window's fold report.
    fold: CreaseState,
    // Title TalkBack says when the open page appears, or null for a page that says none.
    openPageTitle: String?,
) {
    CompositionTestHook.record("wholeWindowDrawing")
    /** Size of the system's window, which is known before anything is measured. */
    val size = LocalWindowInfo.current.containerDpSize
    remember(window) {
        // The panes divide the width, so without it the first frame would put everything into one wide pane.
        Snapshot.withoutReadObservation {
            window.state.offerWidth(size.width.value)
            window.state.offerHeight(size.height.value)
        }
        size
    }
    DisposableEffect(window) {
        onDispose {
            // One answer for the whole app says whether a page covers the player; without this window none does.
            Focus.playerActive.setIfChanged(true)
        }
    }
    generatedScreenHost(fold = fold, reducedMotionProperty = window.state.reducedMotion) {
        deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
        AppWindow(
            state = window.state,
            // Android's screen-reader helpers read a generated element's id as the name of the thing TalkBack is
            // on, as the single generated screens already let them; the test tag carries that id for them.
            modifier = Modifier
                .fillMaxSize()
                .semantics { testTagsAsResourceId = true }
                .onPreviewKeyEvent { event -> window.previewKey?.invoke(event) == true }
                // The window hears of each press and turn of a wheel before what it hits, and takes none of them.
                .pointerInput(window) {
                    awaitPointerEventScope {
                        while (true) {
                            /** Next pointer event, seen before the content takes it. */
                            val event = awaitPointerEvent(PointerEventPass.Initial)
                            if (event.type == PointerEventType.Press || event.type == PointerEventType.Scroll) {
                                /** Where it happened in the window. */
                                val at = event.changes.first().position
                                window.state.deckPointer(at.x.toDp().value, at.y.toDp().value)
                            }
                        }
                    }
                }
                .then(if (openPageTitle == null) Modifier else Modifier.semantics { paneTitle = openPageTitle })
                .compositionTestCounted("windowRoot"),
        )
    }
}
