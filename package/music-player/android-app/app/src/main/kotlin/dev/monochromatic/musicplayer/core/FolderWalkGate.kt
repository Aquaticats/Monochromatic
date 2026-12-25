// Decides whether a return to the front still needs the unseen folder walk: it can be left out when the media index's
// version and generation and the folder observer's change count all match the last finished walk of the process.

// What:     `package dev.monochromatic.musicplayer.core` places this pure rule beside the difference overlay.
// Why:      the gate holds no Android types, so the decision is tested on the host JVM without MediaStore.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `WeakReference` holds a reference that does not keep its object alive.
// Why:      holding the walk's rows in the gate must not stop the previous list from being collected.
//
// In TS you'd write (pseudocode):
// ```ts
// // WeakRef<T>
// ```
import java.lang.ref.WeakReference

// What:     `ConcurrentHashMap` is a map several threads may read and write without a lock of their own.
// Why:      the sweep's thread asks the gate while the main thread records a walk, and no caller waits on the main.
//
// In TS you'd write (pseudocode):
// ```ts
// // a map safe for concurrent use
// ```
import java.util.concurrent.ConcurrentHashMap

// What:     `data class MediaStoreMark(version, generation)` is the pair of MediaStore values Android exposes for a
//           volume: its version text and its generation number.
// Why:      Android changes either value when rows of the volume's audio collection change, so comparing the pair
//           tells whether the index may have moved since the last finished walk.
//
// In TS you'd write (pseudocode):
// ```ts
// type MediaStoreMark = { readonly version: string; readonly generation: number };
// ```
/** One volume's media index version text and generation number, as read from Android. */
data class MediaStoreMark(
    /** MediaStore version text of the volume. */
    val version: String,
    /** MediaStore generation number of the volume. */
    val generation: Long,
)

// What:     `object FolderWalkGate` remembers for each folder the media index mark and folder observer count at its
//           last finished walk of this process.
// Why:      the launch always walks a folder, and a later return to the front can leave the walk out when neither
//           the index nor the folder's own observer reported a change since that finished walk.
//
// In TS you'd write (pseudocode):
// ```ts
// const finishedWalks = new Map<string, { mark: MediaStoreMark; folderChanges: number }>();
// export const FolderWalkGate = { needsWalk, recordFinishedWalk, clear };
// ```
/** Decides whether the unseen folder walk is still needed from the last finished walk of each folder. */
object FolderWalkGate {
    // What:     `private data class FinishedWalk(val mark, val folderChanges)` pairs the two recorded values of one
    //           finished walk.
    // Why:      one value in the map keeps the mark and observer count compared together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type FinishedWalk = { readonly mark: MediaStoreMark; readonly folderChanges: number;
    //   readonly heldRows?: WeakRef<object> };
    // ```
    /** Media index mark and folder observer count at one finished walk. */
    private data class FinishedWalk(
        /** Media index mark the finished walk recorded. */
        val mark: MediaStoreMark,
        /** Folder observer change count when the finished walk started. */
        val folderChanges: Long,
        /** Rows of the library the finished walk left, weakly held, or null when none was named. */
        val heldRows: WeakReference<Any>? = null,
    )

    /** Last finished walk of each folder keyed by granted tree URI text; each entry is one immutable value. */
    private val finished: ConcurrentHashMap<String, FinishedWalk> = ConcurrentHashMap()

    // What:     `fun needsWalk(folderKey, mark, folderChanges): Boolean` answers whether a folder walk is still needed
    //           for the current mark and observer count.
    // Why:      the unseen walk is left out only when the index and the folder's observer both moved nothing since the
    //           last finished walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // needsWalk(folderKey: string, mark: MediaStoreMark, folderChanges: number): boolean {
    //   const last = finished.get(folderKey);
    //   return last === undefined || last.mark.version !== mark.version
    //     || last.mark.generation !== mark.generation || last.folderChanges !== folderChanges;
    // }
    // ```
    /**
     * Reports whether a folder walk is needed for [folderKey] at [mark] and [folderChanges].
     *
     * @param folderKey text of the granted folder tree URI
     * @param mark media index version and generation read now
     * @param folderChanges count of folder observer reports so far
     */
    fun needsWalk(folderKey: String, mark: MediaStoreMark, folderChanges: Long): Boolean {
        // What:     `val last: FinishedWalk = finished[folderKey] ?: return true` treats a folder with no finished walk
        //           of this process as needing one.
        // Why:      the first launch and a newly picked folder always need the walk to learn the difference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = finished.get(folderKey); if (last === undefined) return true;
        // ```
        /** Recorded values of this folder's last finished walk, or null when none finished. */
        val last: FinishedWalk = finished[folderKey] ?: return true
        // What:     `return last.mark != mark || last.folderChanges != folderChanges` compares the remembered mark's
        //           fields and the observer count against today's values.
        // Why:      any difference means the index or the folder's own observer reported something, so the walk runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return last.mark.version !== mark.version || last.mark.generation !== mark.generation
        //   || last.folderChanges !== folderChanges;
        // ```
        return last.mark != mark || last.folderChanges != folderChanges
    }

    // What:     `fun recordFinishedWalk(folderKey, mark, folderChanges)` remembers what one successful walk saw.
    // Why:      the next return to the front compares against this finished walk of the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordFinishedWalk(folderKey: string, mark: MediaStoreMark, folderChanges: number): void {
    //   finished.set(folderKey, { mark, folderChanges });
    // }
    // ```
    /**
     * Records the finished walk of [folderKey] at [mark] and the observer count [folderChanges] it started with.
     *
     * @param folderKey text of the granted folder tree URI
     * @param mark media index version and generation the walk observed
     * @param folderChanges count of folder observer reports the walk started with
     * @param heldRows rows of the library the walk left, or null when the caller names none; held weakly
     */
    fun recordFinishedWalk(
        folderKey: String,
        mark: MediaStoreMark,
        folderChanges: Long,
        heldRows: Any? = null,
    ) {
        finished[folderKey] = FinishedWalk(
            mark = mark,
            folderChanges = folderChanges,
            heldRows = heldRows?.let { rows -> WeakReference(rows) },
        )
    }

    /**
     * Answers the rows the finished walk of [folderKey] at exactly [mark] left, or null when its walk had another
     * mark, none finished, or the rows were collected.
     *
     * @param folderKey text of the granted folder tree URI
     * @param mark media index version and generation read now
     */
    fun finishedRows(folderKey: String, mark: MediaStoreMark): Any? {
        /** Recorded values of this folder's last finished walk, or null when none finished. */
        val last: FinishedWalk = finished[folderKey] ?: return null
        if (last.mark != mark) {
            return null
        }
        return last.heldRows?.get()
    }

    // What:     `fun forgetFinishedWalk(folderKey)` removes the remembered finished walk of one folder, so the next
    //           return to the front asks for a walk again.
    // Why:      an incomplete walk must not leave an earlier complete walk's mark standing as if it were current.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // forgetFinishedWalk(folderKey: string): void { finished.delete(folderKey); }
    // ```
    /**
     * Forgets the finished walk of [folderKey], so the next check needs a walk again.
     *
     * @param folderKey text of the granted folder tree URI
     */
    fun forgetFinishedWalk(folderKey: String) {
        finished.remove(folderKey)
    }

    /** Forgets every finished walk; the tests call this between cases. */
    fun clear() {
        finished.clear()
    }
}
