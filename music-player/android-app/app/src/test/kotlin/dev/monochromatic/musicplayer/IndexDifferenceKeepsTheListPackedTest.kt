// A remembered difference between a folder walk and the media index leaves the listing packed.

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
import dev.monochromatic.musicplayer.core.FolderIndexDifference
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs the media index lists. */
private const val SONGS: Int = 100_000

/** Bytes a song the merged listing may hold; a track object with its two strings is over two hundred. */
private const val MERGED_BYTES_PER_SONG: Long = 150L

/** The merged listing keeps the rows and facts of both sources. */
@RunWith(RobolectricTestRunner::class)
class IndexDifferenceKeepsTheListPackedTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun pathOf(song: Int): String = "Artist %04d/%07d.flac".format(song / 100, song)

    private fun uriOf(song: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/${pathOf(song)}").toString()

    /** The packed listing of [songs], each with its own size and time. */
    private fun listing(songs: Iterable<Int>): List<Track> {
        val builder = PackedTracksBuilder()
        for (song in songs) {
            builder.add(uriOf(song), pathOf(song), 1_000L + song, 2_000L + song, unit = tree.toString())
        }
        return LibraryRows(builder.snapshot())
    }

    @Test
    fun theMergedListingIsPackedAndHoldsWhatBothSourcesSaid() {
        val indexed: List<Track> = listing(0 until SONGS)
        // The walk lacks song 5 and finds one the index does not list yet.
        val walked: List<Track> = listing((0..SONGS).filter { it != 5 })
        val difference: FolderIndexDifference = FolderIndexDifference.between(indexed = indexed, walked = walked)
        assertEquals(setOf(uriOf(5)), difference.indexOnlyUris)
        assertEquals(listOf(uriOf(SONGS)), difference.walkOnlyTracks.map { it.uri })

        val before: Long = liveHeapBytes()
        val merged: List<Track> = difference.applyTo(indexed)
        val perSong: Long = (liveHeapBytes() - before) / SONGS

        println("bytes a song of a merged listing: $perSong")
        val rows: PackedTracks? = merged.packedRows()
        assertNotNull("the merged listing has no packed rows", rows)
        assertTrue("the merged listing holds $perSong bytes a song", perSong <= MERGED_BYTES_PER_SONG)
        assertEquals(SONGS, merged.size)
        val songs: List<Int> = (0..SONGS).filter { it != 5 }.sortedBy { pathOf(it) }
        for (position in songs.indices) {
            val song: Int = songs[position]
            assertEquals(uriOf(song), rows!!.uriAt(position))
            assertEquals(pathOf(song), rows.pathAt(position))
            assertEquals(1_000L + song, rows.sizeBytesAt(position))
            assertEquals(2_000L + song, rows.modifiedMsAt(position))
            assertEquals(tree.toString(), rows.unitAt(position))
        }
    }
}
