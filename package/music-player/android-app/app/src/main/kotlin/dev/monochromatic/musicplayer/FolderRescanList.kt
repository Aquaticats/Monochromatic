// A walk of a folder that is already listed. It keeps only what differs from the list: a bit for each song it found
// again, rows for the songs that are new, and at the end a new order over the same rows. The list it compares with
// is read by path, a binary search for each file, and no second list of the songs is built.

package dev.monochromatic.musicplayer

import java.util.BitSet

/** A walk's result against the list it was compared with. */
internal class Rescanned(
    /** The list after the walk; the very list compared with when nothing differs. */
    val listed: PackedTracks,
    /** The songs the walk itself found, in path order; [listed] when it found all of them. */
    val found: PackedTracks,
    /** The songs that were not in the list before. */
    val added: List<Track>,
    /** The addresses that left the list. */
    val gone: Set<String>,
)

/**
 * Takes one walk's songs and compares each with [listed], whose rows are never written over apart from the size and
 * time of a file that is still where it was.
 */
internal class FolderRescanList(private val listed: PackedTracks, private val unit: String) {
    /** Positions of [listed] the walk found. */
    private val seen = BitSet(listed.size)

    /** Positions of [listed] that a new row replaces, because the provider renamed the file under its address. */
    private val replaced = BitSet(listed.size)

    /** Rows of the songs not listed, after the rows of [listed]; null while there is none. */
    private var builder: PackedTracksBuilder? = null

    /** The number the listed rows have for the walk's unit, or a negative one when they know no such unit. */
    private val knownUnit: Int = listed.rows.units.indexOf(unit)

    /** Compares one found song with the list. */
    fun add(uri: String, displayPath: String, sizeBytes: Long, modifiedMs: Long, name: String) {
        /** Where the list has this song, or -1. */
        val position: Int = listed.unseenPositionOf(displayPath, uri, seen)
        if (position >= 0) {
            seen.set(position)
            if (listed.nameAt(position) == name) {
                /** The row's place in the columns, which the list and the walk's copy of it share. */
                val place: Int = listed.order[position]
                // A block the builder copied has to hear it too.
                if (!listed.isNotKnownYet(position)) {
                    listed.rows.setFacts(place, sizeBytes, modifiedMs)
                    builder?.setFacts(place, sizeBytes, modifiedMs)
                    return
                }
                // A list that was shown before anything was read of its files knows the walk's unit, so its rows
                // are filled where they stand; a second row for each would be a second list.
                if (knownUnit >= 0) {
                    listed.rows.setFirstFacts(place, knownUnit, sizeBytes, modifiedMs)
                    builder?.setFirstFacts(place, knownUnit, sizeBytes, modifiedMs)
                    return
                }
            }
            replaced.set(position)
        }
        /** The builder of the new rows, made for the first of them. */
        val rows: PackedTracksBuilder = builder ?: PackedTracksBuilder().also { made ->
            made.continueFrom(listed.rows)
            builder = made
        }
        rows.add(uri, displayPath, sizeBytes, modifiedMs, name, unit)
    }

    /** The outcome. Only a whole walk takes away the songs it did not find. */
    fun result(complete: Boolean): Rescanned {
        /** The rows, with the new ones after the old. */
        val rows: PackedRows = builder?.rowsAdded() ?: listed.rows
        /** Places of the new rows. */
        val addedPlaces = IntArray(rows.count - listed.rows.count) { listed.rows.count + it }
        /** Addresses of the new rows. */
        val addedUris: Set<String> = addedPlaces.mapTo(HashSet()) { place -> rows.uri(place) }
        /** Positions of [listed] that leave it. */
        val leaving = BitSet(listed.size)
        leaving.or(replaced)
        /** Addresses that left the list. */
        val gone = LinkedHashSet<String>()
        /** A position the walk did not find. */
        var position: Int = seen.nextClearBit(0)
        while (position < listed.size) {
            // An incomplete walk takes nothing away, but a file it found under another path is listed once.
            if (complete || (addedUris.isNotEmpty() && listed.uriAt(position) in addedUris)) {
                leaving.set(position)
                /** The address that goes. */
                val uri: String = listed.uriAt(position)
                if (uri !in addedUris) {
                    gone.add(uri)
                }
            }
            position = seen.nextClearBit(position + 1)
        }
        if (addedPlaces.isEmpty() && leaving.isEmpty) {
            return Rescanned(listed, if (complete) listed else found(listed, rows, addedPlaces), emptyList(), gone)
        }
        /** The old order without what leaves. */
        val kept = IntArray(listed.size - leaving.cardinality())
        /** How many positions are kept. */
        var next = 0
        /** The next position that stays. */
        var staying: Int = leaving.nextClearBit(0)
        while (staying < listed.size) {
            kept[next++] = listed.order[staying]
            staying = leaving.nextClearBit(staying + 1)
        }
        /** The new list over the same rows. */
        val after = PackedTracks(rows, mergedOrder(rows = rows, sorted = kept, added = addedPlaces.copyOf()))
        /** What the walk found, read before the rows may be written anew. */
        val walked: PackedTracks = if (complete) after else found(after, rows, addedPlaces)
        /** The new songs, as records. There are as few of them as the folder changed. */
        val added: List<Track> = AddedRows(rows = rows, from = listed.rows.count, to = rows.count)
        if (rows.count - after.size <= after.size) {
            return Rescanned(after, walked, added, gone)
        }
        // More rows are dead than alive: the living ones are written anew and the old rows are let go.
        /** The same list in rows of its own. */
        val compact: PackedTracks = after.inRowsOfItsOwn()
        return Rescanned(
            listed = compact,
            found = if (complete) compact else walked,
            added = added,
            gone = gone,
        )
    }

    /** The positions of [whole] that the walk found, in path order. */
    private fun found(whole: PackedTracks, rows: PackedRows, addedPlaces: IntArray): PackedTracks {
        /** Places the walk found. */
        val places = BitSet(rows.count)
        /** A position the walk found. */
        var position: Int = seen.nextSetBit(0)
        while (position >= 0) {
            if (!replaced.get(position)) {
                places.set(listed.order[position])
            }
            position = seen.nextSetBit(position + 1)
        }
        for (place in addedPlaces) {
            places.set(place)
        }
        /** Those places in the order of [whole]. */
        val order = IntArray(places.cardinality())
        /** How many of the order are written. */
        var next = 0
        for (place in whole.order) {
            if (places.get(place)) {
                order[next++] = place
            }
        }
        return PackedTracks(rows, order)
    }
}

/**
 * The first position with [path] and [uri] that [taken] does not hold, or -1. A binary search by path, then the
 * songs of that one path.
 */
internal fun PackedTracks.unseenPositionOf(path: String, uri: String, taken: BitSet): Int {
    /** The path looked for. */
    val wanted = PackedPathSpan()
    wanted.whole(packText(path))
    /** The path being compared with it. */
    val here = PackedPathSpan()
    /** Start of the part still searched. */
    var low = 0
    /** End of the part still searched. */
    var high: Int = size
    while (low < high) {
        /** Halfway. */
        val middle: Int = (low + high) ushr 1
        rows.fill(here, order[middle])
        if (here.compareTo(wanted) < 0) {
            low = middle + 1
        } else {
            high = middle
        }
    }
    /** Where the songs of the path are read from, one after another. */
    var position: Int = low
    while (position < size) {
        rows.fill(here, order[position])
        if (here.compareTo(wanted) != 0) {
            break
        }
        if (!taken.get(position) && uriAt(position) == uri) {
            return position
        }
        position += 1
    }
    return -1
}

/**
 * The same list with each song's file facts, in rows that hold nothing else. The measured levels are not copied
 * here: [MusicFolderKnownLevels] carries them over, under its lock, when the app takes the new list.
 */
private fun PackedTracks.inRowsOfItsOwn(): PackedTracks {
    /** The new rows, added in path order. */
    val anew = PackedTracksBuilder()
    for (position in indices) {
        anew.add(
            uri = uriAt(position),
            displayPath = pathAt(position),
            sizeBytes = sizeBytesAt(position),
            modifiedMs = modifiedMsAt(position),
            name = nameAt(position),
            unit = unitAt(position),
        )
    }
    return anew.snapshot()
}
