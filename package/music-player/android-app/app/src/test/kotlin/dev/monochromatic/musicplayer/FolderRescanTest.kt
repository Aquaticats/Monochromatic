// A walk of a folder that is listed already, over an invented provider: what it holds while it runs, and what the
// list is when it ends. The heap counts are taken on the host's JVM, not on ART.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderIndexWalkOverlay
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority of the invented provider. */
private const val AUTHORITY: String = "invented.rescan.provider"

/** Songs in the large invented tree. */
private const val SONGS: Int = 100_000

/** Songs in each folder of the large tree. */
private const val SONGS_PER_FOLDER: Int = 1_000

/** Few changed songs of the large tree. */
private const val FEW: Int = 100

/**
 * The most heap one listed song may take while its folder is walked with few or no songs added: a bit for each, and
 * the collector's noise. A second list takes about 90 bytes a song.
 */
private const val UNCHANGED_BYTES_CEILING: Long = 15L

/** The same with half of the songs new: rows for those alone, half of what a second list takes. */
private const val HALF_NEW_BYTES_CEILING: Long = 60L

/** One invented song: its folder, file name and size. */
private data class Song(val folder: String, val name: String, val size: Long = 1_000L)

/** A walk of a folder against the list it has. */
@RunWith(RobolectricTestRunner::class)
class FolderRescanTest {
    /** The granted tree. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, "primary:Music")

    /** The provider the walk queries. */
    private lateinit var provider: WalkDocumentsProvider

    /** Empties the process-wide maps and makes the provider. */
    @Before
    fun setUp() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        FolderIndexWalkOverlay.clear()
        ChosenFolderWalks.receiver = null
        provider = Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, AUTHORITY)
    }

    /** One row of the invented provider. */
    private fun row(id: String, name: String, mime: String, size: Long): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to size,
        Document.COLUMN_LAST_MODIFIED to 1_700_000_000_123L,
    )

    /** Makes the provider answer [songs], each in its folder, and no rows for the folders in [failing]. */
    private fun holding(
        songs: List<Song>,
        failing: Set<String> = emptySet(),
        idOf: ((String) -> String)? = null,
    ) {
        /** The songs of each folder. */
        val folders: Map<String, List<Song>> = songs.groupBy { song -> song.folder }
        val answers = HashMap<String, FolderAnswer>()
        answers["primary:Music"] = FolderAnswer.Rows(
            (folders.keys + failing).map { folder ->
                row("primary:Music/$folder", folder, Document.MIME_TYPE_DIR, 0L)
            },
        )
        for ((folder, held) in folders) {
            answers["primary:Music/$folder"] = FolderAnswer.Rows(
                held.map { song ->
                    row(idOf?.invoke(song.name) ?: "primary:Music/$folder/${song.name}", song.name, "audio/flac", song.size)
                },
            )
        }
        for (folder in failing) {
            answers["primary:Music/$folder"] = FolderAnswer.NoCursor
        }
        provider.answers = answers
    }

    /** Walks the tree, against [listed] when given. */
    private fun walk(listed: List<Track>? = null): FolderWalkResult = runBlocking {
        SafTreeSource.query(
            ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
            tree,
            listed = listed,
        )
    }

    /** A few songs in two folders. */
    private fun small(): List<Song> = listOf(
        Song("A", "one.flac"),
        Song("A", "two é % #.flac"),
        Song("B", "three.flac"),
        Song("B", "four.flac"),
    )

    /** The paths of a list. */
    private fun paths(tracks: List<Track>): List<String> = tracks.map { track -> track.displayPath }

    /** A walk that finds nothing changed answers the very list it was compared with. */
    @Test
    fun anUnchangedFolderKeepsItsList() {
        holding(small())
        val first: FolderWalkResult = walk()
        val again: FolderWalkResult = walk(first.tracks)
        assertSame((first.tracks as LibraryRows).packed, (again.tracks as LibraryRows).packed)
        assertEquals(first.files.toList(), again.files.toList())
    }

    /** A changed size is in the files the walk answers, and the list stays the one it was. */
    @Test
    fun aChangedFileKeepsItsPlace() {
        holding(small())
        val first: FolderWalkResult = walk()
        holding(small().map { song -> if (song.name == "three.flac") song.copy(size = 2_000L) else song })
        val again: FolderWalkResult = walk(first.tracks)
        assertSame((first.tracks as LibraryRows).packed, (again.tracks as LibraryRows).packed)
        assertEquals(walk().files.toList(), again.files.toList())
    }

    /** Songs added and gone leave the list as a walk of the folder alone would make it. */
    @Test
    fun songsAddedAndGoneChangeTheList() {
        holding(small())
        val first: FolderWalkResult = walk()
        val after: List<Song> = small().filter { song -> song.name != "one.flac" } +
            Song("A", "zero.flac") + Song("C", "new.flac") + Song("A", "a first.flac")
        holding(after)
        val again: FolderWalkResult = walk(first.tracks)
        val alone: FolderWalkResult = walk()
        assertEquals(alone.tracks.toList(), again.tracks.toList())
        assertEquals(alone.files.toList(), again.files.toList())
        assertEquals(4, paths(first.tracks).size)
    }

    /** An incomplete walk takes nothing away, and its files are only the ones it found. */
    @Test
    fun anIncompleteWalkTakesNothingAway() {
        holding(small())
        val first: FolderWalkResult = walk()
        holding(listOf(Song("A", "one.flac"), Song("A", "new.flac")), failing = setOf("B"))
        val again: FolderWalkResult = walk(first.tracks)
        assertEquals(
            listOf("A/new.flac", "A/one.flac", "A/two é % #.flac", "B/four.flac", "B/three.flac"),
            paths(again.tracks).map { path -> path },
        )
        assertEquals(listOf("A/new.flac", "A/one.flac"), again.files.map { file -> file.pathBelowFolder })
    }

    /** More rows gone than left: the living songs are written anew, and the list reads the same. */
    @Test
    fun aListThatMostlyWentIsWrittenAnew() {
        val many: List<Song> = (0 until 3_000).map { number -> Song("A", "%04d.flac".format(number)) }
        holding(many)
        val first: FolderWalkResult = walk()
        holding(many.take(10) + Song("A", "new.flac"))
        val again: FolderWalkResult = walk(first.tracks)
        val rows: PackedRows = (again.tracks as LibraryRows).packed.rows
        assertEquals(11, rows.count)
        assertEquals(walk().tracks.toList(), again.tracks.toList())
        assertEquals(walk().files.toList(), again.files.toList())
    }

    /** Two walks against the same list each add their own songs, and neither writes over the other's. */
    @Test
    fun twoWalksOfOneListDoNotShareNewRows() {
        holding(small())
        val first: FolderWalkResult = walk()
        holding(small() + Song("A", "left.flac"))
        val left: FolderWalkResult = walk(first.tracks)
        holding(small() + Song("A", "right.flac"))
        val right: FolderWalkResult = walk(first.tracks)
        assertTrue("A/left.flac" in paths(left.tracks))
        assertTrue("A/right.flac" in paths(right.tracks))
        assertEquals(5, right.tracks.size)
        assertEquals(5, left.tracks.size)
        assertEquals(4, first.tracks.size)
    }

    /** After songs went, every song left is still found by an address that does not follow from its path. */
    @Test
    fun songsAreFoundByAddressAfterOthersWent() {
        for (idOf in listOf<(String) -> String>({ name -> "msf:${name.length}" }, { name -> "opaque-$name" })) {
            holding(small(), idOf = idOf)
            val first: FolderWalkResult = walk()
            holding(small().filter { song -> song.name != "one.flac" } + Song("B", "one more.flac"), idOf = idOf)
            val again: FolderWalkResult = walk(first.tracks)
            val packed: PackedTracks = (again.tracks as LibraryRows).packed
            assertEquals(4, packed.size)
            for (position in 0 until packed.size) {
                assertEquals(position, packed.positionOfUri(packed.uriAt(position)))
            }
        }
    }

    /** A list of the same rows that fails when a song of it is read. */
    private class Unreadable(override val packed: PackedTracks) : AbstractList<Track>(), PackedBacked {
        override val size: Int get() = packed.size

        override fun get(index: Int): Track = error("song $index of the whole list was read")
    }

    /** Joining an incomplete walk with the list it was compared with reads no song of that list. */
    @Test
    fun anIncompleteWalkDoesNotReadTheWholeListAgain() {
        holding(small())
        val first: FolderWalkResult = walk()
        holding(listOf(Song("A", "one.flac")), failing = setOf("B"))
        val again: FolderWalkResult = walk(first.tracks)
        val tracks: List<Track> = again.tracksKeepingMissing(Unreadable((first.tracks as LibraryRows).packed))
        assertSame(again.tracks, tracks)
    }

    /** A list replaced while the folder was walked is joined with what the walk found. */
    @Test
    fun aListReplacedDuringTheWalkIsNotBroughtBack() {
        holding(small())
        val first: FolderWalkResult = walk()
        holding(listOf(Song("A", "one.flac")), failing = setOf("B"))
        val again: FolderWalkResult = walk(first.tracks)
        val replaced: List<Track> = first.tracks.filter { track -> track.displayPath != "B/four.flac" }
        assertNotSame(again.tracks, again.tracksKeepingMissing(replaced))
        assertTrue("B/four.flac" !in paths(again.tracksKeepingMissing(replaced)))
    }

    /** The end of a walk that found nothing changed reads no song of the list the player holds. */
    @Test
    fun adoptingAnUnchangedListReadsNoSong() {
        holding(small())
        val first: FolderWalkResult = walk()
        val controller = PlayerController(FakeAudioEngine())
        controller.openLibrary(first.tracks)
        runBlocking { controller.reconcileFromScan(Unreadable((first.tracks as LibraryRows).packed)) }
        assertEquals(4, controller.urisSnapshot().size)
    }

    /** What a walk found different is laid over a later index listing, as before. */
    @Test
    fun theDifferenceIsRememberedForTheIndex(): Unit = runBlocking {
        holding(small())
        val first: FolderWalkResult = walk()
        val indexed: List<Track> = first.tracks.toList()
        holding(small().filter { song -> song.name != "one.flac" } + Song("A", "hidden.flac"))
        val again: FolderWalkResult = walk(first.tracks)
        FolderIndexWalkOverlay.record(folderKey = "key", indexed = null, walk = again)
        assertEquals(again.tracks.toList(), FolderIndexWalkOverlay.apply("key", indexed))
        // Walked once more with nothing changed, the difference stays.
        FolderIndexWalkOverlay.record(folderKey = "key", indexed = null, walk = walk(again.tracks))
        assertEquals(again.tracks.toList(), FolderIndexWalkOverlay.apply("key", indexed))
        // The folder as the index has it again takes the difference back.
        holding(small())
        FolderIndexWalkOverlay.record(folderKey = "key", indexed = null, walk = walk(again.tracks))
        assertEquals(indexed, FolderIndexWalkOverlay.apply("key", indexed))
    }

    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** The large tree; [renamed] of its songs, spread over it, have new names, and [resized] new sizes. */
    private fun large(renamed: Int = 0, resized: Int = 0): List<Song> = (0 until SONGS).map { number ->
        val other: Boolean = renamed > 0 && number % (SONGS / renamed) == 0
        val name: String = "%02d - A Track Title %07d${if (other) " (new)" else ""}.flac"
            .format(number % SONGS_PER_FOLDER, number)
        val bigger: Boolean = resized > 0 && number % (SONGS / resized) == 0
        Song("Album ${number / SONGS_PER_FOLDER}", name, if (bigger) 2_000L else 1_000L)
    }

    /** Bytes a listed song the walk of [after] holds when it reaches its last folder. */
    private fun heldDuringRescan(after: List<Song>): Long {
        holding(large())
        val first: FolderWalkResult = walk()
        assertEquals(SONGS, first.tracks.size)
        holding(after)
        // Walked once before the count, so that what the first walk of a changed folder leaves for good (the two
        // process-wide maps' entries of new addresses, their values of changed files) is in both counts.
        walk(first.tracks)
        var during: Long = 0L
        // The walk takes its folders from the end, so the first is its last.
        provider.onQuery = { folder ->
            if (folder == "primary:Music/Album 0") {
                during = heapInUse()
            }
        }
        val before: Long = heapInUse()
        val again: FolderWalkResult = walk(first.tracks)
        provider.onQuery = {}
        assertEquals(SONGS, again.tracks.size)
        val perSong: Long = (during - before) / SONGS
        println("heap held during a rescan of $SONGS songs: $perSong bytes a song")
        return perSong
    }

    /** Nothing changed: no second list. */
    @Test
    fun aRescanWithNothingChangedHoldsNoSecondList() {
        val held: Long = heldDuringRescan(large())
        assertTrue("$held bytes a song with nothing changed", held <= UNCHANGED_BYTES_CEILING)
    }

    /** A hundred files of another size: no second list. */
    @Test
    fun aRescanWithAHundredChangedHoldsNoSecondList() {
        val held: Long = heldDuringRescan(large(resized = FEW))
        assertTrue("$held bytes a song with a hundred changed", held <= UNCHANGED_BYTES_CEILING)
    }

    /** A hundred songs gone and a hundred new: rows for those only. */
    @Test
    fun aRescanWithAHundredRenamedHoldsThoseOnly() {
        val held: Long = heldDuringRescan(large(renamed = FEW))
        assertTrue("$held bytes a song with a hundred renamed", held <= UNCHANGED_BYTES_CEILING)
    }

    /** Half the files of another size: written where the rows are. */
    @Test
    fun aRescanWithHalfChangedHoldsNoSecondList() {
        val held: Long = heldDuringRescan(large(resized = SONGS / 2))
        assertTrue("$held bytes a song with half changed", held <= UNCHANGED_BYTES_CEILING)
    }

    /** Half the songs gone and as many new: rows for the new ones. */
    @Test
    fun aRescanWithHalfRenamedHoldsTheNewOnes() {
        val held: Long = heldDuringRescan(large(renamed = SONGS / 2))
        assertTrue("$held bytes a song with half renamed", held <= HALF_NEW_BYTES_CEILING)
    }
}
