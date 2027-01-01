// A list that was made from the library as it was some time ago, when the library has changed since: what left the
// library in that time is left out of it, and what joined the library is put in. So a song deleted while a scan was
// taken in does not come back, and a song added in that time is not lost.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.compareByCodePoint
import java.util.BitSet

/** The player's library at one moment, which a later moment is compared with. */
internal class LibraryAsItWas(
    /** Address of each song; the very list the player read then, so that a later install shows as another one. */
    val uris: List<String>,
    /** Path of each song below the root, in the order of [uris], which is path order. */
    val paths: List<String>,
    /** How often the library had been closed. A list made before a close is of another library. */
    val closes: Int,
    /** How often the app itself moved a file into or out of the chosen folder when this snapshot was taken. */
    val folderChanges: Long = 0L,
)

/**
 * [tracks] with the songs that left the library between [before] and [now] taken out and those that joined it put
 * in; [tracks] itself when none did. Both libraries are read in path order, side by side, and only the songs that
 * differ are kept. Off the main thread.
 */
internal fun withChangesSince(tracks: List<Track>, before: LibraryAsItWas, now: LibraryAsItWas): List<Track> {
    /** Addresses that left the library. */
    val left = HashSet<String>()
    /** Songs that joined it, in path order. */
    val joined = ArrayList<Track>()
    /** Next position of the library as it was. */
    var old = 0
    /** Next position of the library as it is. */
    var new = 0
    while (old < before.uris.size || new < now.uris.size) {
        /** Which of the two paths comes first; a list that has ended comes last. */
        val order: Int = if (old == before.uris.size) {
            1
        } else if (new == now.uris.size) {
            -1
        } else {
            compareByCodePoint(before.paths[old], now.paths[new])
        }
        if (order == 0 && before.uris[old] == now.uris[new]) {
            old += 1
            new += 1
        } else if (order <= 0) {
            left.add(before.uris[old])
            old += 1
        } else {
            joined.add(Track(uri = now.uris[new], displayPath = now.paths[new]))
            new += 1
        }
    }
    if (left.isEmpty() && joined.isEmpty()) {
        return tracks
    }
    // A song that joined is taken as the library has it now, so [tracks] gives up its own of that address.
    for (track in joined) {
        left.add(track.uri)
    }
    /** The packed list under [tracks], if it has one. */
    val packed: PackedTracks? = (tracks as? PackedBacked)?.packed
    if (packed != null) {
        return LibraryRows(packed.without(left, joined))
    }
    /** The songs of [tracks] that stay, with the joined ones after them. */
    val merged: List<Track> = tracks.filter { track -> track.uri !in left } + joined
    return merged.sortedWith { first, second -> compareByCodePoint(first.displayPath, second.displayPath) }
}

/** This list without the addresses in [left] and with [joined], over the same rows, so that it stays packed. */
private fun PackedTracks.without(left: Set<String>, joined: List<Track>): PackedTracks {
    /** Positions that stay. */
    val staying = BitSet(size)
    for (position in indices) {
        if (uriAt(position) !in left) {
            staying.set(position)
        }
    }
    /** The order of those positions. */
    val kept = IntArray(staying.cardinality())
    /** How many of them are written. */
    var next = 0
    /** A position that stays. */
    var position: Int = staying.nextSetBit(0)
    while (position >= 0) {
        kept[next++] = order[position]
        position = staying.nextSetBit(position + 1)
    }
    if (joined.isEmpty()) {
        return PackedTracks(rows, kept)
    }
    /** A builder that goes on from these rows and leaves them as they are. */
    val builder = PackedTracksBuilder()
    builder.continueFrom(rows)
    for (track in joined) {
        builder.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 0L, modifiedMs = 0L)
    }
    /** The rows with the joined songs after the old. */
    val after: PackedRows = builder.rowsAdded()
    /** Places of the joined songs. */
    val added = IntArray(joined.size) { rows.count + it }
    return PackedTracks(after, mergedOrder(rows = after, sorted = kept, added = added))
}
