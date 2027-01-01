// Handing the rows a listing gathers to whoever draws them, a batch at a time.

// What:     `package ...` is this folder's namespace.
// Why:      The media index listing and the folder walk both use it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `LIBRARY_BATCH_SIZE` is how many songs one batch holds.
// Why:      Both listings hand over at the same count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LIBRARY_BATCH_SIZE } from './core/LibraryBatchSize';
// ```
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE

// What:     `(suspend (List<Track>) -> Unit)?` is an async callback that may be absent.
// Why:      A listing nobody draws while it runs has no one to hand batches to.
//
// In TS you'd write (pseudocode):
// ```ts
// class HandedRows {
//   constructor(private builder: PackedTracksBuilder, private onBatch?: (tracks: Track[]) => Promise<void>) {}
// }
// ```
/** Hands the rows gathered in [builder] to [onBatch], each row once. */
internal class HandedRows(
    private val builder: PackedTracksBuilder,
    private val onBatch: (suspend (List<Track>) -> Unit)?,
) {
    /** Rows handed over so far. */
    private var handed: Int = 0

    /** Hands a batch over once [LIBRARY_BATCH_SIZE] of the [size] gathered rows wait. */
    suspend fun afterAdding(size: Int) {
        if (onBatch != null && size - handed >= LIBRARY_BATCH_SIZE) {
            rest(size)
        }
    }

    /** Hands over the rows that wait, of the [size] gathered. */
    suspend fun rest(size: Int) {
        /** Who takes them, or nobody. */
        val receiver: suspend (List<Track>) -> Unit = onBatch ?: return
        if (size == handed) {
            return
        }
        /** The waiting rows, read where they are gathered. */
        val waiting: List<Track> = AddedRows(rows = builder.rowsAdded(), from = handed, to = size)
        handed = size
        receiver(waiting)
    }
}
