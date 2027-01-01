// What:     `package dev.monochromatic.musicplayer.core` places the track menu actions beside the playback model.
// Why:      The action list is pure data that the menu, its tests, and later wiring can share without Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `enum class TrackMenuAction` declares the six actions of the track context menu in display order.
// Why:      Decision D7 accepts exactly these actions, and a closed enum keeps an extra action out of the menu.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackMenuAction = "play" | "shuffleFromHere" | "details"
//   | "showInFileManager" | "copyFilename" | "moveToTrash";
// ```
/** Closed set of track context menu actions, declared in the order decision D7 displays them. */
enum class TrackMenuAction(
    // What:     `val group: Int` names the divider section that an action belongs to.
    // Why:      Neighbours with equal groups share a section, and a change between neighbours starts a new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // group: number;
    // ```
    /** Divider section of the action; a change between neighbouring actions draws one divider. */
    val group: Int,
    // What:     `val destructive: Boolean` marks the one action that removes the file.
    // Why:      The menu shows destruction with a label and icon as well as the error role, never color alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // destructive: boolean;
    // ```
    /** True only for the action that removes the file from storage. */
    val destructive: Boolean = false,
) {
    // What:     `PLAY(group = 0)` is the first action, in the top section with shuffle.
    // Why:      D7 lists Play first, so playback of the track is the most direct action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // play: { group: 0, destructive: false },
    // ```
    /** Starts playback of the track from its beginning. */
    PLAY(group = 0),

    // What:     `SHUFFLE_FROM_HERE(group = 0)` starts shuffled playback at the track.
    // Why:      D7 places shuffle in the same section as Play because both start playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shuffleFromHere: { group: 0, destructive: false },
    // ```
    /** Starts shuffled playback beginning at the track. */
    SHUFFLE_FROM_HERE(group = 0),

    // What:     `DETAILS(group = 1)` opens the file information for the track.
    // Why:      D7 groups information apart from playback and file-system actions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // details: { group: 1, destructive: false },
    // ```
    /** Shows the file information for the track. */
    DETAILS(group = 1),

    // What:     `SHOW_IN_FILE_MANAGER(group = 2)` reveals the file in the system file manager.
    // Why:      D7 places file-system actions together in the last section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showInFileManager: { group: 2, destructive: false },
    // ```
    /** Reveals the track file in the system file manager. */
    SHOW_IN_FILE_MANAGER(group = 2),

    // What:     `COPY_FILENAME(group = 2)` copies the file name of the track.
    // Why:      D7 places copying the name with the other file-system actions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFilename: { group: 2, destructive: false },
    // ```
    /** Copies the file name of the track to the clipboard. */
    COPY_FILENAME(group = 2),

    // What:     `MOVE_TO_TRASH(group = 2, destructive = true)` is the last action and the only destructive one.
    // Why:      D7 and D8 make this the destructive action; D8 deletes immediately and offers Undo instead of a dialog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // moveToTrash: { group: 2, destructive: true },
    // ```
    /** Moves the track file to the trash, which the menu marks as destructive. */
    MOVE_TO_TRASH(group = 2, destructive = true),
}

// What:     `fun label(action: TrackMenuAction): String` returns the visible wording of one action.
// Why:      The wording is accepted D7 text, so it lives beside the action identities rather than in Compose code.
//
// In TS you'd write (pseudocode):
// ```ts
// function label(action: TrackMenuAction): string { /* exhaustive switch */ }
// ```
/** Returns the exact visible label of an action as accepted in decision D7. */
fun label(action: TrackMenuAction): String = when (action) {
    TrackMenuAction.PLAY -> "Play"
    TrackMenuAction.SHUFFLE_FROM_HERE -> "Start shuffle from here"
    TrackMenuAction.DETAILS -> "File details"
    TrackMenuAction.SHOW_IN_FILE_MANAGER -> "Show in file manager"
    TrackMenuAction.COPY_FILENAME -> "Copy filename"
    TrackMenuAction.MOVE_TO_TRASH -> "Move to trash"
}

// What:     `fun trackMenuActionsFor(): List<TrackMenuAction>` returns the ordered menu for any track.
// Why:      D7 and the accepted study show the same six actions for every track, so no track state is needed.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackMenuActionsFor(): readonly TrackMenuAction[] { return allActions; }
// ```
/**
 * Returns the D7 actions in display order; decision D7 defines no current-track variant.
 * With [includeTrash] false the destructive trash entry is left out for a song whose trash Undo could not restore.
 */
fun trackMenuActionsFor(includeTrash: Boolean = true): List<TrackMenuAction> =
    if (includeTrash) TrackMenuAction.entries else TrackMenuAction.entries.filter { action ->
        action != TrackMenuAction.MOVE_TO_TRASH
    }

// What:     `data class TrackMenuAccessKey(val letter: Char, val labelIndex: Int)` is the access key of one menu row:
//           the
//           letter that runs the row while the menu is open, and the position of that letter in the row's label.
// Why:      D114: every row has one letter, drawn underlined in its label (a second channel besides the letter itself).
//           Holding the position beside the letter lets the popup underline exactly that character.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackMenuAccessKey = { letter: string; labelIndex: number };
// ```
/** The letter that runs a menu row and the index of that letter in the row's label. */
data class TrackMenuAccessKey(
    /** Lowercase letter that runs the row; the key is matched without regard to Shift. */
    val letter: Char,
    /** Index of the letter inside [label] of the row, which the popup draws underlined. */
    val labelIndex: Int,
)

// What:     `fun accessKey(action: TrackMenuAction): TrackMenuAccessKey` is the one table of the menu's access keys.
// Why:      D114 asks for one unique letter per row taken from the row's own words: P in Play, S in Start shuffle from
//           here, D in File details, F in file manager, C in Copy filename and T in trash. The exhaustive `when` makes
//           a new action fail to compile until it gets a letter, and the tests prove the letters are unique.
//
// In TS you'd write (pseudocode):
// ```ts
// const ACCESS_KEYS: Record<TrackMenuAction, { letter: string; labelIndex: number }> = { /* one row per action */ };
// ```
/** Returns the access key of an action: its letter and where that letter sits in the action's label. */
fun accessKey(action: TrackMenuAction): TrackMenuAccessKey = when (action) {
    TrackMenuAction.PLAY -> accessKeyIn(action, word = "play", letter = 'p')
    TrackMenuAction.SHUFFLE_FROM_HERE -> accessKeyIn(action, word = "shuffle", letter = 's')
    TrackMenuAction.DETAILS -> accessKeyIn(action, word = "details", letter = 'd')
    TrackMenuAction.SHOW_IN_FILE_MANAGER -> accessKeyIn(action, word = "file", letter = 'f')
    TrackMenuAction.COPY_FILENAME -> accessKeyIn(action, word = "copy", letter = 'c')
    TrackMenuAction.MOVE_TO_TRASH -> accessKeyIn(action, word = "trash", letter = 't')
}

/** Access key whose letter is the first one of [letter] inside [word] when present, else the label's first [letter]. */
private fun accessKeyIn(action: TrackMenuAction, word: String, letter: Char): TrackMenuAccessKey =
    TrackMenuAccessKey(letter, accessKeyIndex(label = label(action), word = word, letter = letter))

// What:     `fun accessKeyIndex(label: String, word: String, letter: Char): Int` finds where the underline goes.
// Why:      A label edit or translation can drop the row's word or its letter. Adding two indexOf results without a
//           guard would return a negative position that underlines nothing; the fallback keeps a valid occurrence of
//           the letter, and an absent letter fails loudly instead of quietly underlining the wrong character.
//
// In TS you'd write (pseudocode):
// ```ts
// function accessKeyIndex(label: string, word: string, letter: string): number {
//   const text = label.toLowerCase();
//   const wordStart = text.indexOf(word);
//   const letterInWord = word.indexOf(letter);
//   const index = wordStart >= 0 && letterInWord >= 0 ? wordStart + letterInWord : text.indexOf(letter);
//   if (index < 0) throw new Error(`label ${label} has no access letter ${letter}`);
//   return index;
// }
// ```
/**
 * Returns the index of [letter] in [label], preferring the occurrence inside [word].
 *
 * @throws IllegalArgumentException when [label] contains no [letter] to underline
 */
internal fun accessKeyIndex(label: String, word: String, letter: Char): Int {
    /** Lowercased visible label, so matching ignores the capital letter a label starts with. */
    val text: String = label.lowercase()
    /** Start of [word] in [text], or -1 when a wording or translation change removed it. */
    val wordStart: Int = text.indexOf(word)
    /** Offset of [letter] inside [word], or -1 when a table entry named a letter the word lacks. */
    val letterInWord: Int = word.indexOf(letter)
    /** Preferred position inside the word, or the first [letter] elsewhere in the label when the word is gone. */
    val index: Int = if (wordStart >= 0 && letterInWord >= 0) {
        wordStart + letterInWord
    } else {
        text.indexOf(letter)
    }
    require(index >= 0) { "Track menu label \"$label\" has no access key letter '$letter' to underline." }
    return index
}

// What:     `fun trackMenuActionForAccessKey(input: HostKeyInput): TrackMenuAction?` finds the row a key press runs.
// Why:      While the menu is open, a bare letter runs its row. A letter with Control, Alt or Meta held is a chord of
//           the shortcut table, and a repeat of a held key must not run a second row.
//
// In TS you'd write (pseudocode):
// ```ts
// const actionForAccessKey = (k: HostKeyInput) =>
//   k.ctrl || k.alt || k.meta || k.repeat ? null : actions.find((a) => accessKey(a).letter === k.keyName) ?? null;
// ```
/** Returns the menu action whose access letter [input] types with no Control, Alt or Meta held, else null. */
fun trackMenuActionForAccessKey(input: HostKeyInput): TrackMenuAction? {
    if (input.ctrl || input.alt || input.meta || input.repeat) {
        return null
    }
    return TrackMenuAction.entries.firstOrNull { action -> accessKey(action).letter.toString() == input.keyName }
}
