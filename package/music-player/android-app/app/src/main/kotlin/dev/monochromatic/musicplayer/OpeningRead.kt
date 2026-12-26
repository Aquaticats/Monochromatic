// The rows of an opening of the folder's file as its runs arrive, told against the whole list the app will show.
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
 * the file's size and time where it stands. Each song that differs costs one row, and the comparing goes on for the
 * songs after it: the built list goes on from the installed rows, sharing their full blocks and adding only those
 * rows. The installed list is the whole list the app will show, never a part of a list still arriving.
 */
internal class OpeningRead(
    /** The whole list the app had installed as the reading began, or null when no whole list stands yet. */
    private val installed: PackedTracks?,
    /** The folder's address, which is the unit its rows are filed under. */
    private val unit: String,
) {
    /** Rows added beside the installed rows, for the songs the file names that they do not hold as they are. */
    private val built = PackedTracksBuilder()

    // What:     `Boolean` is true or false.
    // Why:      `continueFrom` is called once, before the first row is added beside the installed rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let continued = false;
    // ```
    /** Whether [built] goes on from the rows of [installed] and shares their full blocks. */
    private var continued: Boolean = false

    // What:     `BitSet?` is that set or `null`, TS's `Set<number> | undefined`.
    // Why:      null when no list was installed; otherwise it names the installed positions the file matched so far.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const matched: Set<number> | undefined = installed ? new Set() : undefined;
    // ```
    /** The rows of [installed] named so far, or null when there is no installed list. */
    private val matched: BitSet? = installed?.let { rows -> BitSet(rows.size) }

    /** What is left of the runs a path of which has no address yet, kept until a listing names them. */
    val unnamed: MutableList<MusicFolderAnswer.Opened> = ArrayList()

    /**
     * What:     whether the levels go into the columns of the rows built here.
     * Why:      with no whole list standing, a map from address to level would hold an entry for every measured song.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const levelsInRows = installed === undefined;
     * ```
     */
    val levelsInRows: Boolean get() = installed == null

    /** The whole list the opening compares with, or null when none stands. */
    val installedList: PackedTracks? get() = installed

    /**
     * Takes one song of the file and answers its row among those built here, or one less than the negated matched
     * position of [installed] when it matched a row of that list.
     */
    fun add(uri: String, path: String, held: FileFacts?): Int {
        /** The list the file is compared with, or null. */
        val rows: PackedTracks? = installed
        if (rows != null) {
            // What:     `matched!!` asserts the value is not null, TS's postfix `!`.
            // Why:      a list installed at construction always made the set of matched positions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = matched!;
            // ```
            /** Rows matched so far. */
            val found: BitSet = matched!!
            /** Where the installed list has this song, or -1. */
            val position: Int = rows.unseenPositionOf(path, uri, found)
            if (position >= 0 && takes(rows, position, held)) {
                found.set(position)
                return -1 - position
            }
            // The one row this song costs is added beside the installed rows; later songs still compare with them.
            if (!continued) {
                built.continueFrom(rows.rows)
                continued = true
            }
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

    /** Writes a level into a row [add] answered. */
    fun setKnown(row: Int, known: KnownTrack) {
        built.setKnown(row, known)
    }

    // What:     `IntArray(n)` is `new Int32Array(n)`; `while` repeats while its condition holds.
    // Why:      the positions of the installed rows the file named are gathered in path order for [mergedOrder].
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function placesOf(rows: PackedTracks, found: Set<number>): number[] {
    //   return [...found].map((position) => rows.order[position]);
    // }
    // ```
    /** Places of the installed rows named by the file, in path order. */
    private fun placesOf(rows: PackedTracks, found: BitSet): IntArray {
        /** Places kept. */
        val kept = IntArray(found.cardinality())
        /** How many of them are written. */
        var next = 0
        /** Next matched position. */
        var position: Int = found.nextSetBit(0)
        while (position >= 0) {
            kept[next] = rows.order[position]
            next += 1
            position = found.nextSetBit(position + 1)
        }
        return kept
    }

    /** The opening's list, asked for once every run is in: [installed] itself when the file holds just its songs. */
    fun rows(): PackedTracks {
        /** The list the runs were compared with, or null. */
        val rows: PackedTracks? = installed
        if (rows == null) {
            return built.snapshot()
        }
        /** Rows of [rows] the file named. */
        val found: BitSet = matched!!
        if (!continued && found.cardinality() == rows.size) {
            return rows
        }
        /** Places of the installed rows the file kept, in path order. */
        val kept: IntArray = placesOf(rows, found)
        if (!continued) {
            return PackedTracks(rows.rows, kept)
        }
        /** The rows that stand, the installed rows and the added ones after them. */
        val after: PackedRows = built.rowsAdded()
        /** Places of the rows the file added after the installed ones. */
        val added = IntArray(built.size - rows.rows.count) { rows.rows.count + it }
        return PackedTracks(after, mergedOrder(rows = after, sorted = kept, added = added))
    }
}
