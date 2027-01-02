// What:     `package dev.monochromatic.musicplayer` places the generated whole window beside the host that calls it.
// Why:      The window is drawn from the desktop's `app_window.slint`; the host keeps every state and hands it over part by part.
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
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.generated.AppWindow
import dev.monochromatic.musicplayer.generated.AppWindowState
import dev.monochromatic.musicplayer.generated.support.Prop

// What:     `internal var wholeWindowFromSlintIsOn` says whether the host draws the generated window.
// Why:      The hand-written pages stay on screen until every test is green with the window; the tests turn it on, for one
//           class by writing it and for the whole suite by the property `musicplayer.wholeWindow`. It goes with the
//           hand-written pages.
//
// In TS you'd write (pseudocode):
// ```ts
// export let wholeWindowFromSlintIsOn = process.env.WHOLE_WINDOW === 'true';
// ```
/** Whether the host draws the whole window written from the desktop's files in place of the hand-written pages. */
internal var wholeWindowFromSlintIsOn: Boolean = System.getProperty("musicplayer.wholeWindow") == "true"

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

// What:     `handToWindow { ... }` runs its block while the host composes, before the window below it is drawn.
//           `Snapshot.withoutReadObservation` lets the block compare with what the window holds without the host
//           being run again when that changes.
// Why:      An effect runs after the drawing, so each value would reach the screen one frame late, and the first frame
//           of the app would show an empty window. `rememberUpdatedState` of Compose writes in the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// function handToWindow(write: () => void): void { untracked(write); } // called before the window renders
// ```
/** Writes what the window shows now, in time for the frame that is being made. */
@Composable
internal fun handToWindow(write: () -> Unit) {
    Snapshot.withoutReadObservation(write)
}

// What:     `internal class WholeWindow` holds the generated window's state and the two lists the app draws in it.
// Why:      Each part's file writes into the same window, and the lists need the app's own lazy lists (D214).
//
// In TS you'd write (pseudocode):
// ```ts
// class WholeWindow { folderNames = new FolderNamesHost(); trackList = new WholeWindowTrackList(); state = new AppWindowState(...); }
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
// function WholeWindowDrawing({ window, fold }) { return <GeneratedScreenHost fold={fold}><AppWindow state={window.state} /></GeneratedScreenHost>; }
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
    generatedScreenHost(fold = fold, reducedMotionProperty = window.state.reducedMotion) {
        deckLabelAnswers(widthBeforeLayout = LocalWindowInfo.current.containerDpSize.width.value)
        AppWindow(
            state = window.state,
            modifier = Modifier
                .fillMaxSize()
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
                .then(if (openPageTitle == null) Modifier else Modifier.semantics { paneTitle = openPageTitle }),
        )
    }
}
