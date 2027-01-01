// Joining an unfinished walk with the list before it holds no set of addresses.

// What:     `package ...` is this folder's namespace.
// Why:      The test reads internal declarations of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs the unfinished walk found. */
private const val SONGS: Int = 100_000

/** Bytes a song held midway may be: the gathered rows; a set of addresses alone is over a hundred and fifty. */
private const val MIDWAY_BYTES_PER_SONG: Long = 150L

/** The join asks the walk's own index by address. */
@RunWith(RobolectricTestRunner::class)
class WalkedAndKeptHeapTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun trackOf(song: Int): Track {
        val path = "Artist %04d/%07d.flac".format(song / 100, song)
        return Track(uri = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString(), displayPath = path)
    }

    @Test
    fun theSongsTheWalkFoundAreNotKeptAsStringsWhileTheOthersAreJoined() {
        val builder = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            val track: Track = trackOf(song)
            builder.add(track.uri, track.displayPath, 1L, 1L)
        }
        val walked: List<Track> = LibraryRows(builder.snapshot())
        var before = 0L
        var midway = 0L
        // One song the walk found again and one it did not reach; the second is read after the walk's are gathered.
        val previous: List<Track> = object : AbstractList<Track>() {
            override val size: Int = 2

            override fun get(index: Int): Track {
                if (index == 1 && midway == 0L) {
                    midway = liveHeapBytes() - before
                }
                return trackOf(if (index == 0) 0 else SONGS)
            }
        }

        before = liveHeapBytes()
        val joined: List<Track> = walkedAndKept(walked = walked, previous = previous)

        println("bytes a song held midway through a join: ${midway / SONGS}")
        assertTrue("${midway / SONGS} bytes a song", midway < SONGS * MIDWAY_BYTES_PER_SONG)
        assertEquals(SONGS + 1, joined.size)
    }
}
