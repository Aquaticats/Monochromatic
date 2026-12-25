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
 * the file's size and time where it stands.
 */
internal class OpeningRead(
    /** The list the app had installed as the reading began, or null. */
    private val installed: PackedTracks?,
    /**
     * Whether the levels go into the columns of the rows built here, which is when no list was installed as the
     * reading began: a map from address to level would hold an entry for every measured song of the library.
     */
    val levelsInRows: Boolean,
    /** The folder's address, which is the unit its rows are filed under. */
    private val unit: String,
) {
    /** Rows built, once the file named a song [installed] does not hold as it is. */
    private val built = PackedTracksBuilder()

    /** The rows of [installed] named so far, or null once rows are built. */
    private var matched: BitSet? = installed?.let { rows -> BitSet(rows.size) }

    /** What is left of the runs a path of which has no address yet, kept until a listing names them. */
    val unnamed: MutableList<MusicFolderAnswer.Opened> = ArrayList()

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

    /** Builds the rows matched so far after all, and ends the comparing. */
    private fun buildMatched() {
        /** Rows matched so far. */
        val found: BitSet = matched ?: return
        matched = null
        /** The list they are read from. */
        val rows: PackedTracks = installed ?: return
        var position: Int = found.nextSetBit(0)
        while (position >= 0) {
            built.add(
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

    /** Writes a level into a row [add] answered. */
    fun setKnown(row: Int, known: KnownTrack) {
        built.setKnown(row, known)
    }

    /** The opening's list, asked for once every run is in: [installed] itself when the file holds just its songs. */
    fun rows(): PackedTracks {
        if (installed != null && matched?.cardinality() == installed.size) {
            return installed
        }
        buildMatched()
        return built.snapshot()
    }
}
