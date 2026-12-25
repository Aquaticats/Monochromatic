// What a listing of Android's media index keeps of the songs it finds: rows in a packed list, which the batches and
// the listing's answer both read. No `Track` is held for a song; one is made when somebody asks for it.

package dev.monochromatic.musicplayer

// What:     `BitSet` is a growable set of small whole numbers, one bit each.
// Why:      which rows of the held list the listing has come across takes a bit a song.
//
// In TS you'd write (pseudocode):
// ```ts
// const matched = new Set<number>();
// ```
import java.util.BitSet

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
internal class MediaIndexListing(
    private val onBatch: (suspend (List<Track>) -> Unit)?,
    /**
     * The list the app holds of the same folder, for a listing that takes no batches. While every row the listing
     * finds is one of its rows, with the same signature, nothing is built; a listing that finds all of them and no
     * other answers with this list.
     */
    private val held: PackedTracks? = null,
) {
    /** The rows of [held] found so far, or null once a row was found that [held] does not hold as it is. */
    private var matched: BitSet? = held?.takeIf { onBatch == null }?.let { rows -> BitSet(rows.size) }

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

    /** Hands the gathered rows over in batches. */
    private val handing = HandedRows(builder, onBatch)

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
        size += 1
        if (matches(uri, displayPath, sizeBytes, modifiedMs)) {
            return
        }
        builder.add(uri, displayPath, sizeBytes, modifiedMs, name, unit)
        handing.afterAdding(size)
    }

    /**
     * Whether [held] holds this song as it is, noting its row. At the first song it does not, the rows matched
     * until then are built after all, and no later song is compared.
     */
    private fun matches(uri: String, displayPath: String, sizeBytes: Long, modifiedMs: Long): Boolean {
        /** Rows matched so far, while the comparing goes on. */
        val found: BitSet = matched ?: return false
        /** Where the held list has this song, or -1. */
        val position: Int = held!!.unseenPositionOf(displayPath, uri, found)
        if (position >= 0 && held.signatureAt(position) == signatureOfFacts(sizeBytes, modifiedMs)) {
            found.set(position)
            return true
        }
        buildMatched()
        return false
    }

    /** Adds the rows of [held] the listing matched to the listing's own, and ends the comparing. */
    private fun buildMatched() {
        /** Rows matched so far. */
        val found: BitSet = matched ?: return
        matched = null
        /** The list they are read from. */
        val rows: PackedTracks = held ?: return
        var position: Int = found.nextSetBit(0)
        while (position >= 0) {
            builder.add(
                uri = rows.uriAt(position),
                displayPath = rows.pathAt(position),
                sizeBytes = rows.sizeBytesAt(position),
                modifiedMs = rows.modifiedMsAt(position),
                name = rows.nameAt(position),
                unit = rows.unitAt(position),
            )
            position = found.nextSetBit(position + 1)
        }
    }

    /** Hands over the songs no batch carried yet, however few. */
    suspend fun handOverRest() {
        handing.rest(size)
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
        if (held != null && matched?.cardinality() == held.size && size == held.size) {
            return LibraryRows(held)
        }
        buildMatched()
        /** The sorted rows. */
        val packed: Lazy<PackedTracks> = lazy { builder.snapshot() }
        if (onBatch == null) {
            packed.value
        }
        return LibraryRows(size, packed)
    }
}
