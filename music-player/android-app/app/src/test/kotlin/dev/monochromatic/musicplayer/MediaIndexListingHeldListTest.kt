// A listing of the media index compared with the list the app holds.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import androidx.test.core.app.ApplicationProvider
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs listed: more than one block of rows. */
private const val SONGS: Int = 1_500

/** The index answers with the held list while nothing differs, and with a whole list of its own otherwise. */
@RunWith(RobolectricTestRunner::class)
class MediaIndexListingHeldListTest {
    private val application: Application = ApplicationProvider.getApplicationContext()

    private fun listed(songs: Iterable<Int>, held: PackedTracks?): PackedTracks {
        installListing(songs)
        return runBlocking { FolderIndexSource.query(application, listedTree(), held) }!!.packedRows()!!
    }

    private fun assertSameRows(expected: PackedTracks, actual: PackedTracks) {
        assertEquals(expected.size, actual.size)
        for (at in 0 until expected.size) {
            assertEquals(expected.pathAt(at), actual.pathAt(at))
            assertEquals(expected.sizeBytesAt(at), actual.sizeBytesAt(at))
            assertEquals(expected.modifiedMsAt(at), actual.modifiedMsAt(at))
            assertEquals(expected.unitAt(at), actual.unitAt(at))
        }
    }

    @Test
    fun theHeldListItselfAnswersAListingThatFindsTheSame() {
        val held: PackedTracks = listed(0 until SONGS, null)
        assertSame(held.rows, listed(0 until SONGS, held).rows)
    }

    @Test
    fun aSongAddedOrGoneMakesAWholeList() {
        val held: PackedTracks = listed(0 until SONGS, null)
        for (songs in listOf(0 until SONGS + 1, 0 until SONGS - 1, (0 until SONGS) - 700 + SONGS)) {
            val anew: PackedTracks = listed(songs, null)
            val compared: PackedTracks = listed(songs, held)
            assertNotSame(held.rows, compared.rows)
            assertSameRows(anew, compared)
        }
    }
}
