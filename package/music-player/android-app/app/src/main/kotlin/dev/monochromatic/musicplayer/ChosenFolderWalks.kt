// Where every finished walk of a folder goes, so the library in the chosen folder sees each one.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the folder walk reports here without knowing who listens.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Uri` is a parsed address.
// Why:      a walk is named by the folder it walked.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri
// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

/**
 * What:
 * `object` holding one replaceable receiver.
 * Why:
 * the walk has no `Context`; the application sets the receiver once at its start.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export const chosenFolderWalks = { receiver: null as ((folder: string, walk) => void) | null };
 * ```
 */
internal object ChosenFolderWalks {
    /** Who takes the walks, or null before the application set one; it must return at once. */
    @Volatile
    var receiver: ((String, FolderWalkResult) -> Unit)? = null

    /** Hands one walk on. */
    fun hand(treeUri: Uri, walk: FolderWalkResult) {
        receiver?.invoke(treeUri.toString(), walk)
    }
}
