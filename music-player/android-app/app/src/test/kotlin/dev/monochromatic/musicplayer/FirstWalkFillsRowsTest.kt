// The first walk over a list shown before anything was read of its files.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.FolderWalkResult
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Folder the walk files its rows under. */
private const val UNIT: String = "content://invented.documents/tree/root"

/** Songs of the list. */
private const val SONGS: Int = 3

/** A walk fills the rows it was compared with and makes no second row for any of them. */
@RunWith(RobolectricTestRunner::class)
class FirstWalkFillsRowsTest {
    @Test
    fun theRowsAlreadyShownAreFilledWhereTheyStand() {
        val builder = PackedTracksBuilder()
        builder.knowsUnit(UNIT)
        for (song in 0 until SONGS) {
            builder.add(uri = "$UNIT/document/opaque-$song", displayPath = "$song.flac", sizeBytes = 0L, modifiedMs = 0L)
        }
        val listed: PackedTracks = builder.snapshot()
        val found = FolderWalkList(unit = UNIT, onBatch = null, listed = listed)
        runBlocking {
            for (song in 0 until SONGS) {
                found.add("$UNIT/document/opaque-$song", "$song.flac", 10L + song, 20L + song, "$song.flac")
            }
        }
        val walk: FolderWalkResult = found.result(true)
        val rows: PackedTracks = walk.tracks.packedRows()!!
        assertSame(listed.rows, rows.rows)
        assertEquals(SONGS, rows.size)
        assertEquals(12L, rows.sizeBytesAt(2))
        assertEquals(22L, rows.modifiedMsAt(2))
        assertEquals(UNIT, rows.unitAt(2))
    }
}
