// What a listing of Android's media index keeps of the songs it finds: rows in a packed list, which the batches and
// the listing's answer both read. No `Track` is held for a song; one is made when somebody asks for it.

package dev.monochromatic.musicplayer

// What:     `import ...LIBRARY_BATCH_SIZE` brings in the number 128, how many songs one streamed batch holds.
// Why:      a streaming listing hands songs over at that count, as the folder walk does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LIBRARY_BATCH_SIZE } from "./core/BatchEmitGate";
// ```
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE

/**
 * What:
 *     `class MediaIndexListing` collects the songs one query of the media index finds. `onBatch` is an optional
 *     callback (`(suspend (List<Track>) -> Unit)?`: a function that may wait, or `null`). `internal` means only
 *     this app sees it; `private val` keeps the callback as a read-only private field.
 * Why:
 *     Both sources that read the media index add each song here instead of to a list of `Track` objects, so the
 *     songs are held once.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MediaIndexListing { add(song): Promise<void>; handOverRest(): Promise<void>; tracks(): readonly Track[] }
 * ```
 */
internal class MediaIndexListing(private val onBatch: (suspend (List<Track>) -> Unit)?) {
    /**
     * What:
     *     `PackedTracksBuilder()` makes the growing form of the packed list: a few large arrays, not one object
     *     for each song.
     * Why:
     *     It is the one place the listing keeps what it found.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * private readonly builder = new PackedTracksBuilder();
     * ```
     */
    private val builder = PackedTracksBuilder()

    /** Rows that a batch has carried already; it stays zero without [onBatch]. */
    private var handed: Int = 0

    /**
     * What:
     *     `var size: Int` with `private set` is a field that anybody reads and only this class writes. `Int` is a
     *     32-bit whole number, not `Long`: a list holds fewer than two thousand million rows.
     * Why:
     *     The caller logs it, and an empty listing of a folder sends it to the folder walk.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * get size(): number
     * ```
     */
    var size: Int = 0
        private set

    // What:     `suspend fun add(...)` is a function that may wait, like TS's `async`. `Long` is a 64-bit whole
    //           number, which a byte size or a time in milliseconds needs; `Int` stops at two thousand million.
    // Why:      a full batch is handed over at once, and the receiver may wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async add(uri: string, displayPath: string, sizeBytes: number, modifiedMs: number, name: string, unit: string)
    // ```
    /**
     * Adds one song, and hands a batch over when it is full. [name] is the provider's own file name, which may
     * differ from the last part of [displayPath]; [unit] is the media volume or the picked tree.
     */
    suspend fun add(uri: String, displayPath: String, sizeBytes: Long, modifiedMs: Long, name: String, unit: String) {
        builder.add(uri, displayPath, sizeBytes, modifiedMs, name, unit)
        size += 1
        if (onBatch != null && size - handed >= LIBRARY_BATCH_SIZE) {
            handOverRest()
        }
    }

    /** Hands over the songs no batch carried yet, however few. */
    suspend fun handOverRest() {
        // What:     `val receiver = onBatch ?: return` takes the callback, or leaves the function when it is
        //           `null` (`?:` is TS's `??`).
        // Why:      a listing without a receiver streams nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.onBatch === null) return;
        // ```
        /** The callback of a streaming listing. */
        val receiver: suspend (List<Track>) -> Unit = onBatch ?: return
        if (size == handed) {
            return
        }
        // What:     `AddedRows(rows = ..., from = ..., to = ...)` is a list that reads a range of the builder's
        //           rows. The `name = value` form passes each argument by its name.
        // Why:      the scan takes the rows from where the listing keeps them; no record of them is made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = new AddedRows(this.builder.rowsAdded(), this.handed, this.size);
        // ```
        /** The rows no batch carried. */
        val rest: List<Track> = AddedRows(rows = builder.rowsAdded(), from = handed, to = size)
        handed = size
        receiver(rest)
    }

    // What:     `lazy { ... }` wraps a value that is computed at the first `.value`, once. `LibraryRows` is a
    //           read-only list over the sorted rows that makes a `Track` when one is read.
    // Why:      a streaming listing's receiver sorts the rows itself, so the answer is sorted only when somebody
    //           reads a song of it. A listing without a receiver is read at once, and is sorted here, on the
    //           thread that read the cursor.
    // Gotcha:   the answer is not a copy: each read makes a new `Track`, equal to the last one but not the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packed = once(() => builder.snapshot()); if (onBatch === null) packed();
    // ```
    /** The listing's songs as a view of the rows it added, sorted by display path in code point order. */
    fun tracks(): List<Track> {
        /** The sorted rows. */
        val packed: Lazy<PackedTracks> = lazy { builder.snapshot() }
        if (onBatch == null) {
            packed.value
        }
        return LibraryRows(size, packed)
    }
}
