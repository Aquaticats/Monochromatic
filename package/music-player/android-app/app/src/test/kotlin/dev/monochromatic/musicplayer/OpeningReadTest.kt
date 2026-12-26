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
private const val SONGS: Int = 5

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
        val reading = OpeningRead(installed = rows, unit = FOLDER)
        for (song in 0 until songs) {
            reading.add(uriOf(song), "$song.flac", facts)
        }
        return reading.rows()
    }

    // What:     `PackedTracksBuilder()` is the growing form of the packed list; `snapshot()` makes the list.
    // Why:      each case needs known facts on installed rows to tell a changed file from the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function listed(songs: number): PackedTracks { const b = new PackedTracksBuilder(); ...; return b.snapshot(); }
    // ```
    /** Installed rows with size and time of their own, in path order. */
    private fun listed(songs: Int): PackedTracks {
        val builder = PackedTracksBuilder()
        builder.knowsUnit(FOLDER)
        for (song in 0 until songs) {
            builder.add(
                uri = uriOf(song),
                displayPath = "$song.flac",
                sizeBytes = 5_000L + song,
                modifiedMs = 5_000L + song,
            )
        }
        return builder.snapshot()
    }

    /** Facts the file gives song [song] when nothing changed. */
    private fun factsOf(song: Int): FileFacts = FileFacts(5_000L + song, 5_000L + song)

    /** Reads [songs] in the order given into a fresh opening against [rows]. */
    private fun readIn(rows: PackedTracks, songs: List<Int>, facts: (Int) -> FileFacts = ::factsOf): PackedTracks {
        val reading = OpeningRead(installed = rows, unit = FOLDER)
        for (song in songs) {
            reading.add(uriOf(song), "$song.flac", facts(song))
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

    /** One changed song costs one row, and the songs after it still compare with the installed rows. */
    @Test
    fun oneChangedSongCostsOneRow() {
        val rows: PackedTracks = listed(SONGS)
        val changed = FileFacts(9_000L, 9_000L)
        val anew: PackedTracks =
            readIn(rows, (0 until SONGS).toList()) { song -> if (song == 1) changed else factsOf(song) }
        assertEquals(SONGS, anew.size)
        assertEquals("one row was added beside the installed rows", rows.rows.count + 1, anew.rows.count)
        val at: Int = anew.positionOfPath("1.flac")
        assertEquals(changed.sizeBytes, anew.sizeBytesAt(at))
        assertEquals(changed.modifiedMs, anew.modifiedMsAt(at))
    }

    /** A song gone from the file leaves the list, while a new song costs one row. */
    @Test
    fun aGoneSongLeavesTheListAndANewOneCostsOneRow() {
        val rows: PackedTracks = listed(SONGS)
        val fresh: Int = SONGS
        val reading = OpeningRead(installed = rows, unit = FOLDER)
        reading.add(uriOf(fresh), "$fresh.flac", FileFacts(7_000L, 7_000L))
        for (song in (0 until SONGS - 1).reversed()) {
            reading.add(uriOf(song), "$song.flac", factsOf(song))
        }
        val anew: PackedTracks = reading.rows()
        assertEquals(SONGS, anew.size)
        assertEquals(rows.rows.count + 1, anew.rows.count)
        assertEquals(-1, anew.positionOfPath("${SONGS - 1}.flac"))
        assertEquals(7_000L, anew.sizeBytesAt(anew.positionOfPath("$fresh.flac")))
    }

    /** One new song costs one row, also when it stands first among the installed songs. */
    @Test
    fun oneNewSongCostsOneRow() {
        val rows: PackedTracks = listed(SONGS)
        val fresh: Int = SONGS
        val freshFacts = FileFacts(7_000L, 7_000L)
        val reading = OpeningRead(installed = rows, unit = FOLDER)
        reading.add(uriOf(fresh), "$fresh.flac", freshFacts)
        for (song in 0 until SONGS) {
            reading.add(uriOf(song), "$song.flac", factsOf(song))
        }
        val anew: PackedTracks = reading.rows()
        assertEquals(SONGS + 1, anew.size)
        assertEquals(rows.rows.count + 1, anew.rows.count)
        assertEquals(freshFacts.sizeBytes, anew.sizeBytesAt(anew.positionOfPath("$fresh.flac")))
    }

    /** The file's songs in another order still match the installed rows, and only what differs costs a row. */
    @Test
    fun theFilesSongsInAnotherOrderMatchBySongAndCostOnlyWhatDiffers() {
        val rows: PackedTracks = listed(SONGS)
        val changed = FileFacts(9_000L, 9_000L)
        val anew: PackedTracks = readIn(rows, listOf(4, 2, 0, 1, 3)) { song ->
            if (song == 0) changed else factsOf(song)
        }
        assertEquals(SONGS, anew.size)
        assertEquals(rows.rows.count + 1, anew.rows.count)
        assertEquals(changed.sizeBytes, anew.sizeBytesAt(anew.positionOfPath("0.flac")))
        assertEquals(factsOf(4).sizeBytes, anew.sizeBytesAt(anew.positionOfPath("4.flac")))
    }
}
