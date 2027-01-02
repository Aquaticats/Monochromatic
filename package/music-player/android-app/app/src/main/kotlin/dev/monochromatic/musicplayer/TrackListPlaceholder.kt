// The first-run message: its words, its buttons' actions, what a screen reader hears, and the wait before the
// loading notice shows. The generated FirstRunPane in the whole window draws the message itself.

// What:     `package dev.monochromatic.musicplayer` places the message builder beside the player composables.
// Why:      The activity builds the message and the window draws it, both from this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL` brings in the label of the action that
//           asks for music access.
// Why:      That one label decides whether the filled button runs the access ask or opens a folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ALLOW_ACCESS_LABEL } from "./core/FirstRunState";
// ```
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL

// What:     `import dev.monochromatic.musicplayer.core.FirstRunCopy` brings in the words of one state.
// Why:      The message carries their words and the screen reader speaks them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FirstRunCopy } from "./core/FirstRunState";
// ```
import dev.monochromatic.musicplayer.core.FirstRunCopy

// What:     `import dev.monochromatic.musicplayer.core.FirstRunState` brings in the name of one state.
// Why:      The builder turns one state's name into the words and buttons its message shows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FirstRunState } from "./core/FirstRunState";
// ```
import dev.monochromatic.musicplayer.core.FirstRunState

// What:     `import dev.monochromatic.musicplayer.core.firstRunCopy` brings in the function that returns the words.
// Why:      The words of each state live once in core and both apps' first start use them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { firstRunCopy } from "./core/FirstRunState";
// ```
import dev.monochromatic.musicplayer.core.firstRunCopy

/** Text of the loading notice shown while a library load runs longer than [LOADING_NOTICE_DELAY_MS]. */
internal const val LOADING_NOTICE_TEXT: String = "Loading your library…"

/**
 * Wait before the app says that it is loading: the loading notice, and the waiting circle on a row whose track is
 * being opened. A launch whose media index answer arrives first, and a file that opens at once, never show it.
 *
 * On the owner's Pixel 6 the media index answered in about 0.1 s and the first frame came after 500 to 650 ms, while
 * the folder walk took about 10 s for 4,414 tracks
 * (`doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md`).
 */
internal const val LOADING_NOTICE_DELAY_MS: Long = 500L

// What:     `data class TrackListMessage(...)` is one message with the actions of its buttons; `() -> Unit` is a
//           callback that returns nothing and `?` allows null.
// Why:      The pane reports presses and never asks for a permission or opens a picker itself.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackListMessage = { copy: FirstRunCopy; onPrimary(): void; onSecondary: (() -> void) | null };
// ```
/** The words shown where the tracks would be, and what their buttons do. */
data class TrackListMessage(
    /** Headline, sentence and button labels. */
    val copy: FirstRunCopy,
    /** Runs the filled button. */
    val onPrimary: () -> Unit,
    /** Runs the outlined button, or null when the state has none. */
    val onSecondary: (() -> Unit)?,
)

// What:     `fun trackListMessage(...)` builds the message of one state. `if (...) a else b` is an expression,
//           like a ternary.
// Why:      The filled button of the two states without access asks for access; every other one opens a folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackListMessage(state, folderName, onAllowAccess, onOpenFolder): TrackListMessage
// ```
/**
 * Returns the message of one state with its buttons wired.
 *
 * @param state state the open source is in
 * @param folderName name of the held folder, required by the two folder states
 * @param onAllowAccess performs the action of the Allow access button
 * @param onOpenFolder opens the folder picker
 * @return the words and the actions
 */
internal fun trackListMessage(
    state: FirstRunState,
    folderName: String?,
    onAllowAccess: () -> Unit,
    onOpenFolder: () -> Unit,
): TrackListMessage {
    /** Words of the state. */
    val copy: FirstRunCopy = firstRunCopy(state = state, folderName = folderName)
    return TrackListMessage(
        copy = copy,
        onPrimary = if (copy.primaryAction == ALLOW_ACCESS_LABEL) onAllowAccess else onOpenFolder,
        onSecondary = if (copy.secondaryAction == null) null else onOpenFolder,
    )
}

/**
 * Returns what a screen reader says for a message.
 *
 * @param copy words of the message
 * @return headline and sentence as one text
 */
internal fun spokenMessage(copy: FirstRunCopy): String = copy.title + "\n" + copy.body
