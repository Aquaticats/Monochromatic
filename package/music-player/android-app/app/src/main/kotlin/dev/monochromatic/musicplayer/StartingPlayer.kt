// What:     `StartingPlayer.kt` draws the player's own frame before the playback service has bound.
// Why:      The first frame must show the player's shape rather than an empty starting gate, and the service binds
//           a moment later; the frame needs no controller data to draw the player chrome.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.layout.Box` gives the frame the caller's modifier.
// Why:      The starting frame wraps the generated window in one box that takes the modifier the caller hands it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.fillMaxSize` lets the box fill the room its parent offers.
// Why:      The window fills the screen, as it does inside the bound host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.runtime.Composable` marks the starting-frame function as a Compose component.
// Why:      The activity mounts it inside `setContent`, so it must emit UI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FC } from "react";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.remember` keeps the window and the model across redraws.
// Why:      The same generated window state must stay alive while the starting frame stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState } from 'react';
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.Modifier` is the layout/style chain type the composable accepts.
// Why:      The caller can size the starting frame the same way it sizes other screen roots.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CSSProperties } from "react";
// ```
import androidx.compose.ui.Modifier

// What:     `import dev.monochromatic.musicplayer.queue.PlaybackMode` names the four-state playback mode enum.
// Why:      The transport deck's empty model needs a concrete mode value to draw its control.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `import dev.monochromatic.musicplayer.core.HostKeyZone` names the list that holds keyboard focus.
// Why:      The window's first frame reports no list focused, as the bound host's first frame does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HostKeyZone } from "./core/HostKeyboardModel";
// ```
import dev.monochromatic.musicplayer.core.HostKeyZone

// What:     `import dev.monochromatic.musicplayer.core.PlayerContentModel` is the plain snapshot the window draws.
// Why:      One empty model lets the real window draw before any controller or library exists.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PlayerContentModel } from "./core/PlayerContentModel";
// ```
import dev.monochromatic.musicplayer.core.PlayerContentModel

// What:     `import dev.monochromatic.musicplayer.core.buildPlayerContent` builds that snapshot from page and deck
//           values.
// Why:      Reusing the production builder keeps the starting frame shaped exactly like the bound player.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildPlayerContent } from "./core/PlayerContentModel";
// ```
import dev.monochromatic.musicplayer.core.buildPlayerContent

// What:     `import dev.monochromatic.musicplayer.core.libraryDisplayName` names the source in the empty heading.
// Why:      The starting frame's top bar and folder pane use the same library name rule as the bound player.
//
// In TS you'd write (pseudocode):
// ```ts
// import { libraryDisplayName } from "./core/FolderDisplayName";
// ```
import dev.monochromatic.musicplayer.core.libraryDisplayName

// What:     `internal fun startingPlayerModel()` is the empty model the starting frame draws.
// Why:      The player's chrome draws from one model, so an empty model gives the real window before any library
//           data exists.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingPlayerModel(libraryName?: string): PlayerContentModel {
//   return buildPlayerContent([], 0, [], [], null, null, false, PlaybackMode.IN_ORDER, 0, 0);
// }
// ```
/** Returns the empty player model the starting frame draws before the playback service binds. */
internal fun startingPlayerModel(
    libraryName: String = libraryDisplayName(null),
    folderOpen: Boolean = false,
): PlayerContentModel =
    buildPlayerContent(
        pageLabels = emptyList(),
        selectedPage = 0,
        pageItems = emptyList(),
        playingItems = emptyList(),
        playingPageIndex = null,
        currentIndex = null,
        playing = false,
        mode = PlaybackMode.IN_ORDER,
        positionSec = 0.0,
        durationSec = 0.0,
        libraryName = libraryName,
        folderOpen = folderOpen,
        entries = emptyList(),
        sections = emptyList(),
    )

// What:     `private val startingDeckActions` is the no-op transport callback bundle of the starting frame.
// Why:      The deck draws its controls from callbacks; before the service binds there is nothing for them to do.
//
// In TS you'd write (pseudocode):
// ```ts
// const startingDeckActions = { onSeek() {}, onPrevious() {}, onTogglePlay() {}, onNext() {}, onSelectMode() {} };
// ```
/** No-op transport callbacks of the starting frame, which has no controller to drive yet. */
private val startingDeckActions: TransportDeckActions = TransportDeckActions(
    onSeek = { },
    onPrevious = { },
    onTogglePlay = { },
    onNext = { },
    onSelectMode = { },
)

// What:     `private val startingActions` is the no-op action bundle the starting frame's player page uses.
// Why:      The same window parts take one action object; with no controller yet every action is a no-op.
//
// In TS you'd write (pseudocode):
// ```ts
// const startingActions = {
//   onToggleFolderPicker() {}, onSelectFolder() {}, onOpen() {}, onSettings() {}, onPlay() {},
//   deck: startingDeckActions, onSearch: null,
// };
// ```
/** No-op player-screen callbacks of the starting frame, which has no controller to drive yet. */
private val startingActions: PlayerContentActions = PlayerContentActions(
    onToggleFolderPicker = { },
    onSelectFolder = { },
    onOpen = { },
    onSettings = { },
    onPlay = { },
    deck = startingDeckActions,
    onSearch = null,
)

// What:     `@Composable internal fun startingPlayerContent(...)` draws the generated window while the service binds.
// Why:      Replacing the text gate with the real window removes the blank screen the person saw first, and the same
//           first values mean nothing jumps when the bound host takes over.
//
// In TS you'd write (pseudocode):
// ```ts
// function startingPlayerContent(props: { modifier?: Modifier; libraryName?: string }) {
//   return <WholeWindowDrawing window={windowWithFirstValues} fold={crease} />;
// }
// ```
/**
 * Draws the generated window with an empty model until the playback service binds.
 *
 * @param modifier modifier applied to the starting frame's root box
 * @param libraryName name of the opened folder, or the media library name, for the folder pane heading
 * @param placeholder what stands where the tracks would be; null in the app, which knows nothing yet
 * @param folderOpen true when a chosen folder is open, whose name the narrow header then shows
 */
@Composable
internal fun startingPlayerContent(
    modifier: Modifier = Modifier,
    libraryName: String = libraryDisplayName(null),
    placeholder: TrackListPlaceholder? = null,
    folderOpen: Boolean = false,
) {
    /** The generated window, kept for as long as the starting frame stands. */
    val window: WholeWindow = remember { WholeWindow() }
    /** The empty player model the starting frame draws. */
    val model: PlayerContentModel = remember(libraryName, folderOpen) {
        startingPlayerModel(libraryName = libraryName, folderOpen = folderOpen)
    }
    /** The message queue of the starting frame, which holds no message yet. */
    val feedback: FeedbackHostState = remember { FeedbackHostState() }
    /** The window's fold report, read so the frame keeps the same clearances as the bound player. */
    val crease = rememberCrease()
    // What:     Each part fills the window with the first values the bound host writes for the player route.
    // Why:      The real host takes over a moment later, and with the same values nothing jumps when it does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fillWholeWindowWithFirstValues(window, model, startingActions, placeholder, feedback);
    // ```
    wholeWindowFocus(
        window = window,
        zoneFocused = HostKeyZone.NONE,
        pendingFocus = null,
        // No list takes focus before the controller exists.
        requestFocusZone = { },
        reportZone = { _, _ -> },
    )
    wholeWindowInsets(window = window)
    wholeWindowDeck(
        window = window,
        deck = model.deck,
        actions = startingDeckActions,
    )
    wholeWindowFirstStart(
        window = window,
        message = placeholder?.message,
        loading = placeholder?.loading ?: false,
    )
    wholeWindowFolders(
        window = window,
        model = model,
        pickerOpen = false,
        actions = startingActions,
    )
    wholeWindowHeaders(
        window = window,
        actions = startingActions,
        hasFolders = model.sections.isNotEmpty(),
    )
    wholeWindowFrame(
        window = window,
        route = PlayerRoute.Player,
        settingsIsWide = false,
        actions = startingActions,
        onGo = { },
    )
    wholeWindowMessages(
        window = window,
        feedback = feedback,
        onAction = { },
    )
    wholeWindowReadingOrder(window = window)
    wholeWindowTracks(
        window = window,
        model = model,
        currentIndex = null,
        trackName = "",
        actions = startingActions,
    )
    Box(modifier = modifier.fillMaxSize()) {
        wholeWindowDrawing(
            window = window,
            fold = crease,
            openPageTitle = null,
        )
    }
}
