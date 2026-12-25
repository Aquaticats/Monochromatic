// An opening of the folder's file told against the list already installed.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Folder the rows are filed under. */
private const val FOLDER: String = "content://invented.documents/tree/root"

/** Songs of the installed list. */
private const val SONGS: Int = 3

/** An opening that names the installed songs builds no list of its own. */
@RunWith(RobolectricTestRunner::class)
class OpeningReadTest {
    private fun installed(sizeBytes: Long): PackedTracks {
        val builder = PackedTracksBuilder()
        builder.knowsUnit(FOLDER)
        for (song in 0 until SONGS) {
            builder.add(uri = uriOf(song), displayPath = "$song.flac", sizeBytes = sizeBytes, modifiedMs = sizeBytes)
        }
        return builder.snapshot()
    }

    private fun uriOf(song: Int): String = "$FOLDER/document/opaque-$song"

    private fun read(rows: PackedTracks, songs: Int, facts: FileFacts): PackedTracks {
        val reading = OpeningRead(installed = rows, levelsInRows = false, unit = FOLDER)
        for (song in 0 until songs) {
            reading.add(uriOf(song), "$song.flac", facts)
        }
        return reading.rows()
    }

    @Test
    fun unreadRowsTakeTheFilesFactsWhereTheyStand() {
        val rows: PackedTracks = installed(0L)
        assertSame(rows, read(rows, SONGS, FileFacts(7L, 9_000L)))
        assertEquals(7L, rows.sizeBytesAt(SONGS - 1))
        assertEquals(FOLDER, rows.unitAt(SONGS - 1))
    }

    @Test
    fun aFileThatDiffersMakesAListOfItsOwn() {
        val rows: PackedTracks = installed(5_000L)
        for ((songs, facts) in listOf(SONGS to FileFacts(8L, 5_000L), SONGS - 1 to FileFacts(5_000L, 5_000L))) {
            val anew: PackedTracks = read(rows, songs, facts)
            assertNotSame(rows, anew)
            assertEquals(songs, anew.size)
            assertEquals(facts.sizeBytes, anew.sizeBytesAt(songs - 1))
        }
        assertEquals(5_000L, rows.sizeBytesAt(0))
    }
}
