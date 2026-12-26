// The rows of an opening of the folder's file as its runs arrive, told against the list the app has installed.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `BitSet` is a growable set of small whole numbers, one bit each.
// Why:      which rows of the installed list the file has named takes a bit a song.
//
// In TS you'd write (pseudocode):
// ```ts
// const matched = new Set<number>();
// ```
import java.util.BitSet

/**
 * The rows of an opening being read run by run, and the runs a path of which has no address yet.
 *
 * While every song of the runs is one of the [installed] list, with the same facts, nothing is built: the installed
 * list is what the opening answers, and no second list stands beside it. A row of it that nothing was read of takes
 * the file's size and time where it stands. The first song that differs makes the built list go on from the
 * installed rows, sharing their full blocks and adding only the songs that are new.
 */
internal class OpeningRead(
    /** The list the app had installed as the reading began, or null. */
    private val installed: PackedTracks?,
    /** The folder's address, which is the unit its rows are filed under. */
    private val unit: String,
) {
    /** Rows added, once the file named a song [installed] does not hold as it is. */
    private val built = PackedTracksBuilder()

    /** Whether [built] goes on from the rows of [installed] and shares their full blocks. */
    private var continued: Boolean = false

    /** The rows of [installed] named so far, or null once rows are built. */
    private var matched: BitSet? = installed?.let { rows -> BitSet(rows.size) }

    /** The positions of [installed] that were matched when the comparing ended, for [rows]. */
    private var matchedWhenBuilt: BitSet? = null

    /** What is left of the runs a path of which has no address yet, kept until a listing names them. */
    val unnamed: MutableList<MusicFolderAnswer.Opened> = ArrayList()

    /**
     * What:     whether the levels go into the columns of the rows built here.
     * Why:      with no list installed, a map from address to level would hold an entry for every measured song.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const levelsInRows = installed === undefined;
     * ```
     */
    val levelsInRows: Boolean get() = installed == null

    /** Takes one song of the file, and answers its row among those built here, or -1 when none was built for it. */
    fun add(uri: String, path: String, held: FileFacts?): Int {
        /** Rows matched so far, while the comparing goes on. */
        val found: BitSet? = matched
        if (found != null && installed != null) {
            /** Where the installed list has this song, or -1. */
            val position: Int = installed.unseenPositionOf(path, uri, found)
            if (position >= 0 && takes(installed, position, held)) {
                found.set(position)
                return -1
            }
            buildMatched()
        }
        built.add(
            uri = uri,
            displayPath = path,
            sizeBytes = held?.sizeBytes ?: 0L,
            modifiedMs = held?.modifiedMs ?: 0L,
            unit = if (held == null) "" else unit,
        )
        return built.size - 1
    }

    /** Whether the installed row at [position] stands for the file's song, filled from [held] if it was unread. */
    private fun takes(rows: PackedTracks, position: Int, held: FileFacts?): Boolean {
        if (held == null) {
            return true
        }
        if (!rows.isNotKnownYet(position)) {
            return rows.signatureAt(position) == signatureOfFacts(held.sizeBytes, held.modifiedMs)
        }
        /** The number the rows have for this folder, or a negative one. */
        val number: Int = rows.rows.units.indexOf(unit)
        if (number < 0) {
            return false
        }
        rows.rows.setFirstFacts(rows.order[position], number, held.sizeBytes, held.modifiedMs)
        return true
    }

    /**
     * What:     starts the built list from the installed rows the runs matched so far.
     * Why:      adding the first differing song then shares every full block of rows instead of copying them.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function buildMatched() {
     *   const found = matched; if (!found) return; matched = null;
     *   if (installed) {
     *     if (!continued) { built.continueFrom(installed.rows); continued = true; }
     *     matchedWhenBuilt = found;
     *   }
     * }
     * ```
     */
    private fun buildMatched() {
        /** Rows matched so far. */
        val found: BitSet = matched ?: return
        matched = null
        /** The list the runs were compared with, or null. */
        val rows: PackedTracks? = installed
        if (rows != null) {
            if (!continued) {
                built.continueFrom(rows.rows)
                continued = true
            }
            matchedWhenBuilt = found
        }
    }

    /** Writes a level into a row [add] answered. */
    fun setKnown(row: Int, known: KnownTrack) {
        built.setKnown(row, known)
    }

    /** The opening's list, asked for once every run is in: [installed] itself when the file holds just its songs. */
    fun rows(): PackedTracks {
        /** The list the runs were compared with, or null. */
        val rows: PackedTracks? = installed
        if (rows != null && matched?.cardinality() == rows.size) {
            return rows
        }
        // First the building, which says what matched: a song gone from the file matched nothing and is left out.
        buildMatched()
        /** The matched positions kept when the comparing ended, or null. */
        val keptPositions: BitSet? = matchedWhenBuilt
        if (rows != null && keptPositions != null) {
            /** The rows that stand, the installed rows and the added ones after them. */
            val after: PackedRows = built.rowsAdded()
            /** Places of the installed rows the file kept, in path order. */
            val kept = IntArray(keptPositions.cardinality())
            /** How many of them are written. */
            var next = 0
            /** Next matched position. */
            var position: Int = keptPositions.nextSetBit(0)
            while (position >= 0) {
                kept[next] = rows.order[position]
                next += 1
                position = keptPositions.nextSetBit(position + 1)
            }
            /** Places of the rows the file added after the installed ones. */
            val added = IntArray(built.size - rows.rows.count) { rows.rows.count + it }
            return PackedTracks(after, mergedOrder(rows = after, sorted = kept, added = added))
        }
        return built.snapshot()
    }
}
