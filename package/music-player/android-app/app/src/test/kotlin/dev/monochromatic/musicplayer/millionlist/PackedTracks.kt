// A prototype, not used by the app: the track list held as a few big arrays instead of objects per track.
// The plan package/music-player/design/plan-a-million-tracks-on-android.md counts it against today's list with
// MillionTrackListProbeTest.

// What:     `package` names the folder of names these declarations belong to.
// Why:      The prototype stays beside the tests and out of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.millionlist

// What:     Android's parsed address type.
// Why:      A track address has its path percent-encoded by `Uri.encode`, the same way Android builds it.
//
// In TS you'd write (pseudocode):
// ```ts
// const encoded = encodeURIComponent(path);
// ```
import android.net.Uri
// What:     the app's record of one track: address and display path.
// Why:      A row is made into the record the rest of the app already reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Track } from '../Track';
// ```
import dev.monochromatic.musicplayer.Track

// What:     `class PackedBytes` is a growable block of bytes. `ByteArray` (not `String`, not `List<Byte>`) is one object of one byte per element, like `Uint8Array`.
// Why:      Names stored one after another cost their UTF-8 bytes, with no object header for each.
//
// In TS you'd write (pseudocode):
// ```ts
// class PackedBytes { bytes: Uint8Array; used: number }
// ```
internal class PackedBytes {
    // `var` may be assigned again, like `let`; the block is replaced by a larger one when full.
    var bytes: ByteArray = ByteArray(1024)
        private set

    /** How many bytes of the block hold text. */
    var used: Int = 0
        private set

    // What:     `add` copies `text` to the end of the block and returns where it starts. `Int` is a 32-bit whole number (the sibling `Long` costs twice as much and a block never reaches 2 GB).
    // Why:      The caller keeps only that place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // add(text: Uint8Array): number
    // ```
    fun add(text: ByteArray): Int {
        while (used + text.size > bytes.size) {
            // `copyOf` makes a longer copy, here half as long again.
            bytes = bytes.copyOf(bytes.size + bytes.size / 2)
        }
        // `copyInto` writes this array into another at a place.
        text.copyInto(bytes, used)
        val start: Int = used
        used += text.size
        return start
    }
}

// What:     `class PackedTracks` holds tracks as columns: one array per fact, the same place in each array for the same track. `IntArray`, `LongArray`, `FloatArray` hold numbers with no object for each (their siblings `List<Int>` and friends make one object per number).
// Why:      A million tracks become about a dozen objects.
//
// In TS you'd write (pseudocode):
// ```ts
// class PackedTracks { folderOf: Int32Array; nameStart: Int32Array; size: BigInt64Array; }
// ```
internal class PackedTracks(capacity: Int, private val treeAddress: String, private val treeDocument: String) {
    // Each folder's path once, and every file name once, as UTF-8 bytes.
    val folderText = PackedBytes()
    val nameText = PackedBytes()
    var folderStart = IntArray(1024)
    val folderOf = IntArray(capacity)
    val nameStart = IntArray(capacity + 1)
    // What the scan reads with a row: the change signature and the cache metadata are computed from these.
    val size = LongArray(capacity)
    val modified = LongArray(capacity)
    // What measuring knows of a track; `NaN` stands for "not known".
    val gain = FloatArray(capacity) { Float.NaN }
    val peak = FloatArray(capacity) { Float.NaN }
    val seconds = FloatArray(capacity) { Float.NaN }
    val kind = ByteArray(capacity)
    // The list order: `order[position]` is the place in the columns above.
    var order = IntArray(0)

    var count: Int = 0
        private set
    private var folders: Int = 0
    // `HashMap` is a `Map`; it only lives while tracks are added.
    private val folderByPath = HashMap<String, Int>()

    // What:     `append` stores one listed file. `substringBeforeLast` cuts a string at its last `/`. `getOrPut` returns the value under a key, making it with the block when absent.
    // Why:      A folder of twelve files stores its path once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // append(path: string, bytes: bigint, ms: bigint): void
    // ```
    fun append(path: String, sizeBytes: Long, modifiedMs: Long) {
        val folder: String = path.substringBeforeLast('/', "")
        val folderPlace: Int = folderByPath.getOrPut(folder) {
            if (folders + 2 > folderStart.size) {
                folderStart = folderStart.copyOf(folderStart.size * 2)
            }
            // `encodeToByteArray` is `new TextEncoder().encode`.
            folderText.add(folder.encodeToByteArray())
            folders += 1
            folderStart[folders] = folderText.used
            folders - 1
        }
        folderOf[count] = folderPlace
        nameText.add(path.substringAfterLast('/').encodeToByteArray())
        count += 1
        nameStart[count] = nameText.used
        size[count - 1] = sizeBytes
        modified[count - 1] = modifiedMs
    }

    // What:     `pathBytes` joins the folder and name of the track at `place` into one new byte array.
    // Why:      Comparing and decoding need the whole path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pathBytes(place: number): Uint8Array
    // ```
    fun pathBytes(place: Int): ByteArray {
        val folder: Int = folderOf[place]
        // `until` and `copyOfRange` take a start and an end, the end not included, like `slice`.
        val head: ByteArray = folderText.bytes.copyOfRange(folderStart[folder], folderStart[folder + 1])
        val tail: ByteArray = nameText.bytes.copyOfRange(nameStart[place], nameStart[place + 1])
        if (head.isEmpty()) {
            return tail
        }
        // `'/'.code.toByte()` is the slash as one byte; `+` joins arrays.
        return head + '/'.code.toByte() + tail
    }

    /** Makes the record of the row at a list position: the only place objects are made. */
    fun trackAt(position: Int): Track {
        val path: String = pathBytes(order[position]).decodeToString()
        // `"$a$b"` is a template string. The address is not stored, it follows from the tree and the path.
        val address: String = "$treeAddress/document/${Uri.encode("$treeDocument/$path")}"
        return Track(uri = address, displayPath = path)
    }

    // What:     `sortAll` orders every place by path bytes. `compareUnsigned` compares two byte arrays; UTF-8 bytes order exactly as code points do, which is the order the app sorts by.
    // Why:      Sorting reads bytes and moves 4-byte numbers, with no string made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sortAll(): void
    // ```
    fun sortAll() {
        // `IntArray(n) { it }` is `Array.from({ length: n }, (_, i) => i)`.
        val places = IntArray(count) { it }
        mergeSort(places, IntArray(count), 0, count)
        order = places
    }

    // What:     a merge sort over an `IntArray`; `mid` splits the range and the two halves are merged through `spare`. `ushr 1` halves a number.
    // Why:      Kotlin sorts an `IntArray` only by its numbers, and sorting boxed numbers with a comparator would make an object per track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function mergeSort(a: Int32Array, spare: Int32Array, from: number, to: number)
    // ```
    private fun mergeSort(places: IntArray, spare: IntArray, from: Int, to: Int) {
        if (to - from < 2) {
            return
        }
        val mid: Int = (from + to) ushr 1
        mergeSort(places, spare, from, mid)
        mergeSort(places, spare, mid, to)
        if (compare(places[mid - 1], places[mid]) <= 0) {
            return
        }
        places.copyInto(spare, from, from, mid)
        var left: Int = from
        var right: Int = mid
        var out: Int = from
        while (left < mid && right < to) {
            if (compare(spare[left], places[right]) <= 0) {
                places[out++] = spare[left++]
            } else {
                places[out++] = places[right++]
            }
        }
        while (left < mid) {
            places[out++] = spare[left++]
        }
    }

    /** Orders two tracks by their path bytes. */
    private fun compare(first: Int, second: Int): Int =
        java.util.Arrays.compareUnsigned(pathBytes(first), pathBytes(second))

    // What:     `positionOfPath` is a binary search; `?:` is not needed, `-1` means absent.
    // Why:      Finding the playing track again costs about twenty comparisons, where today's `uris.indexOf` reads the whole list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // positionOfPath(path: string): number
    // ```
    fun positionOfPath(path: String): Int {
        val wanted: ByteArray = path.encodeToByteArray()
        var low = 0
        var high: Int = order.size
        while (low < high) {
            val mid: Int = (low + high) ushr 1
            val answer: Int = java.util.Arrays.compareUnsigned(pathBytes(order[mid]), wanted)
            if (answer == 0) {
                return mid
            }
            if (answer < 0) {
                low = mid + 1
            } else {
                high = mid
            }
        }
        return -1
    }

    // What:     `mergeArrivals` puts the tracks appended since the last sort into the order: each is placed by binary search and the runs between are copied whole.
    // Why:      A scan publishes in batches, and only the batch is compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mergeArrivals(from: number): void
    // ```
    fun mergeArrivals(from: Int) {
        val added = IntArray(count - from) { from + it }
        mergeSort(added, IntArray(added.size), 0, added.size)
        val merged = IntArray(order.size + added.size)
        var taken = 0
        var out = 0
        for (place in added) {
            var low: Int = taken
            var high: Int = order.size
            while (low < high) {
                val mid: Int = (low + high) ushr 1
                if (compare(order[mid], place) <= 0) {
                    low = mid + 1
                } else {
                    high = mid
                }
            }
            order.copyInto(merged, out, taken, low)
            out += low - taken
            taken = low
            merged[out++] = place
        }
        order.copyInto(merged, out, taken, order.size)
        order = merged
    }

    // What:     `pages` splits the positions by first folder name; each page is an `IntArray` of positions.
    // Why:      The screen lists one page, and four bytes a track is all a page needs to hold. Letter pages for files outside any folder are left out of the prototype.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pages(): { label: string; positions: Int32Array }[]
    // ```
    fun pages(): List<Pair<String, IntArray>> {
        // `LinkedHashMap` keeps the order keys were added in, like a JS `Map`.
        val rows = LinkedHashMap<String, MutableList<IntArray>>()
        var start = 0
        var label = ""
        for (position in 0 until order.size) {
            val folder: Int = folderOf[order[position]]
            val here: String = labelOf(folder)
            if (position > 0 && here != label) {
                rows.getOrPut(label) { ArrayList() }.add(IntArray(position - start) { start + it })
                start = position
            }
            label = here
        }
        if (order.isNotEmpty()) {
            rows.getOrPut(label) { ArrayList() }.add(IntArray(order.size - start) { start + it })
        }
        // `map` over the entries; `reduce` joins the runs of one label.
        return rows.map { entry -> entry.key to entry.value.reduce { all, next -> all + next } }
    }

    /** The first folder name of a folder's path, decoded once per folder. */
    private val labels = HashMap<Int, String>()

    private fun labelOf(folder: Int): String = labels.getOrPut(folder) {
        folderText.bytes.copyOfRange(folderStart[folder], folderStart[folder + 1]).decodeToString().substringBefore('/')
    }

    /** Drops the helpers only adding needs, and the spare room of the text blocks is counted as it stands. */
    fun doneAdding() {
        folderByPath.clear()
        labels.clear()
    }
}
