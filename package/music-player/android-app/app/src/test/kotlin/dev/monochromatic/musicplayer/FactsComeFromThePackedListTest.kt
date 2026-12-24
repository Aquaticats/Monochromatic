// What is read about a song's file (size, time, name, folder, unit) stands in the columns of the packed list. These
// cases take it through each source's whole scan, and ask for it where the list has changed or has no such song.

package dev.monochromatic.musicplayer

import android.app.Application
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.PageTracks
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.tracksAfterWalk
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Authority of the invented provider of the walked tree. */
private const val AUTHORITY: String = "invented.facts.provider"

/** A time with milliseconds, as a document provider may give it. */
private const val WALKED_MODIFIED_MS: Long = 1_700_000_000_123L

/** The same time's whole second. */
private const val WALKED_WHOLE_MS: Long = 1_700_000_000_000L

/** Byte size of each invented song. */
private const val SIZE: Long = 4_321L

/** Songs of the invented media index. */
private const val LISTED_SONGS: Int = 3

/** The facts of a song, read from the packed list. */
@RunWith(RobolectricTestRunner::class)
class FactsComeFromThePackedListTest {
    /** The walked tree. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, "primary:Music")

    /** Forgets the lists of earlier cases. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        ChosenFolderWalks.receiver = null
    }

    /** One row of the invented provider. */
    private fun row(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to SIZE,
        Document.COLUMN_LAST_MODIFIED to WALKED_MODIFIED_MS,
    )

    /** Walks a tree with one song at its top and one in an album, as a scan does, and returns the scan. */
    private fun walkedScan(): ListedScan {
        /** The provider the walk queries. */
        val provider: WalkDocumentsProvider =
            Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, AUTHORITY)
        provider.answers = hashMapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(
                    row("primary:Music/Album", "Album", Document.MIME_TYPE_DIR),
                    row("primary:Music/top.flac", "top.flac", "audio/flac"),
                ),
            ),
            "primary:Music/Album" to FolderAnswer.Rows(listOf(row("primary:Music/Album/in.flac", "in.flac", "audio/flac"))),
        )
        return scanListing { onBatch ->
            SafTreeSource.query(
                ApplicationProvider.getApplicationContext<Application>().contentResolver,
                tree,
                onBatch,
            ).tracks
        }
    }

    /** What the peak cache is told and what the fingerprint is made of, for a song of the folder walk. */
    private fun walkedMeta(folder: String, name: String): TrackFingerprint.CacheMeta = TrackFingerprint.CacheMeta(
        folder = folder,
        name = name,
        size = SIZE,
        mtimeNs = WALKED_WHOLE_MS * 1_000_000L,
        unit = tree.toString(),
    )

    /** A walked song keys as before: whole second in the key, the milliseconds kept for older records. */
    @Test
    fun aWholeFolderWalkGivesEachSongItsFacts() {
        /** The finished scan. */
        val scan: ListedScan = walkedScan()
        /** Songs by display path. */
        val songs: Map<String, String> = scan.library!!.associate { track -> track.displayPath to track.uri }
        assertEquals(walkedMeta("Music", "top.flac"), TrackCacheMetadata.of(songs.getValue("top.flac")))
        assertEquals(walkedMeta("Album", "in.flac"), TrackCacheMetadata.of(songs.getValue("Album/in.flac")))
        /** One address. */
        val uri: String = songs.getValue("Album/in.flac")
        assertEquals(TrackSignatures.signatureOf(SIZE, WALKED_WHOLE_MS), TrackSignatures.of(uri))
        assertEquals(TrackSignatures.signatureOf(SIZE, WALKED_MODIFIED_MS), TrackSignatures.exactOf(uri))
        assertEquals(walkedMeta("Album", "in.flac"), runBlocking { TrackFingerprint.metaOf(context(), Uri.parse(uri)) })
    }

    /** The app under test. */
    private fun context(): Application = ApplicationProvider.getApplicationContext()

    /** The facts of each invented song of the media index, whose unit is [unit]. */
    private fun assertListed(scan: ListedScan, unit: String) {
        assertEquals(LISTED_SONGS, scan.library!!.size)
        for (song in 0 until LISTED_SONGS) {
            /** The address, found by the invented file's name. */
            val uri: String = scan.library!!.single { track -> track.displayPath.endsWith(listedNameOf(song)) }.uri
            /** The index's time, in milliseconds. */
            val modifiedMs: Long = (LISTED_FIRST_SECOND + song) * 1_000L
            assertEquals(
                TrackFingerprint.CacheMeta(
                    folder = "Album 0",
                    name = listedNameOf(song),
                    size = listedSizeOf(song),
                    mtimeNs = modifiedMs * 1_000_000L,
                    unit = unit,
                ),
                TrackCacheMetadata.of(uri),
            )
            assertEquals(TrackSignatures.signatureOf(listedSizeOf(song), modifiedMs), TrackSignatures.of(uri))
            assertEquals(0L, TrackSignatures.exactOf(uri))
        }
    }

    /** The whole-device listing keys under the media volume. */
    @Test
    fun aWholeDeviceListingGivesEachSongItsFacts() {
        installListing(0 until LISTED_SONGS)
        assertListed(scanTheDevice(), "external_primary")
    }

    /** The chosen folder listed from the media index keys under the tree, as the walk of it does. */
    @Test
    fun anIndexedFolderGivesEachSongItsFacts() {
        installListing(0 until LISTED_SONGS)
        assertListed(scanTheIndexedFolder(), listedTree().toString())
    }

    /** A list of one row for each path, under addresses of one tree. */
    private fun listed(vararg paths: String, sizeBytes: Long = SIZE): List<Track> {
        /** The rows. */
        val builder = PackedTracksBuilder()
        for (path in paths) {
            builder.add(
                DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString(),
                path,
                sizeBytes,
                WALKED_MODIFIED_MS,
                unit = tree.toString(),
            )
        }
        return LibraryRows(builder.snapshot())
    }

    /** A song that left the list while it plays is still keyed as before; one that was not playing is not held. */
    @Test
    fun theLoadedSongKeepsItsFactsWhenItLeavesTheList() {
        /** The list before and after. */
        val before: List<Track> = listed("a.flac", "b.flac", "c.flac")
        /** The controller playing the first song. */
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(buildLibrary(before), feedSearch = false)
        controller.playIndex(0)
        shadowOf(Looper.getMainLooper()).idle()
        /** The loaded address. */
        val playing: String = controller.loadedUriSnapshot()!!
        controller.openBuilt(buildLibrary(listed("c.flac")), feedSearch = false)
        assertEquals(walkedMeta("Music", "a.flac"), TrackCacheMetadata.of(playing))
        controller.openBuilt(buildLibrary(listed("c.flac")), feedSearch = false)
        assertEquals("still held after another list", walkedMeta("Music", "a.flac"), TrackCacheMetadata.of(playing))
        assertNull(TrackCacheMetadata.of(before[1].uri))
        controller.release()
        assertNull(TrackCacheMetadata.of(playing))
    }

    /** A scan that finds the same songs still says what their files are now. */
    @Test
    fun aScanThatChangesNoSongUpdatesSizeAndTime() {
        /** The controller. */
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(buildLibrary(listed("a.flac")), feedSearch = false)
        /** The same song, edited. */
        val edited: List<Track> = listed("a.flac", sizeBytes = SIZE + 1)
        runBlocking { controller.reconcileFromScan(edited) }
        assertEquals(TrackSignatures.signatureOf(SIZE + 1, WALKED_WHOLE_MS), TrackSignatures.of(edited[0].uri))
    }

    /** An incomplete walk's merge keeps the facts of the songs it did not reach. */
    @Test
    fun anIncompleteWalkKeepsTheFactsOfBothLists() {
        /** What the walk found, and what was shown. */
        val merged: List<Track> = tracksAfterWalk(
            walked = listed("b.flac"),
            previous = listed("a.flac", "b.flac"),
            complete = false,
        )
        assertEquals(listOf("a.flac", "b.flac"), merged.map { track -> track.displayPath })
        PlayerController(FakeAudioEngine()).openBuilt(buildLibrary(merged), feedSearch = false)
        assertEquals(walkedMeta("Music", "a.flac"), TrackCacheMetadata.of(merged[0].uri))
        assertEquals(walkedMeta("Music", "b.flac"), TrackCacheMetadata.of(merged[1].uri))
    }

    /** A list of records, as a folder's held list opens, takes the scan's rows though the songs are the same. */
    @Test
    fun aScanOfTheSameSongsGivesAListOfRecordsItsFacts() {
        /** The scan's list. */
        val scanned: List<Track> = listed("a.flac")
        /** The controller, showing records of the same song. */
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(buildLibrary(ArrayList(scanned)), feedSearch = false)
        assertNull(TrackCacheMetadata.of(scanned[0].uri))
        runBlocking { controller.reconcileFromScan(scanned) }
        assertEquals(walkedMeta("Music", "a.flac"), TrackCacheMetadata.of(scanned[0].uri))
    }

    /** A song that joined while a scan ran has a row of no size and time, which is not a file of no size. */
    @Test
    fun aSongThatJoinedDuringAScanIsNotKnownUntilTheNextWalk() {
        /** A list with one walked song and one put in by its address and path alone. */
        val builder = PackedTracksBuilder()
        /** The walked song and the joined one. */
        val songs: List<Track> = listed("a.flac", "b.flac")
        builder.add(songs[0].uri, "a.flac", SIZE, WALKED_MODIFIED_MS, unit = tree.toString())
        builder.add(songs[1].uri, "b.flac", 0L, 0L)
        /** That list, installed. */
        val joined: PackedTracks = builder.snapshot()
        /** The controller. */
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(buildLibrary(LibraryRows(joined)), feedSearch = false)
        assertNull(TrackCacheMetadata.of(songs[1].uri))
        assertEquals(0L, TrackSignatures.of(songs[1].uri))
        runBlocking { controller.reconcileFromScan(songs) }
        assertEquals(walkedMeta("Music", "b.flac"), TrackCacheMetadata.of(songs[1].uri))
        // The walk that compares with such a list makes the row anew.
        /** The comparison of a walk with the joined list. */
        val rescan = FolderRescanList(joined, tree.toString())
        for (song in songs) {
            rescan.add(song.uri, song.displayPath, SIZE, WALKED_MODIFIED_MS, song.displayPath)
        }
        /** The list after the walk. */
        val after: PackedTracks = rescan.result(complete = true).listed
        assertEquals(walkedMeta("Music", "b.flac"), after.factsAt(1, songs[1].uri).cacheMeta())
    }

    /** A sweep's plan reads each signature from the rows, and a list the ledger knows leaves nothing to do. */
    @Test
    fun aSweepIsPlannedFromTheRows() {
        /** The list swept. */
        val songs: List<Track> = listed("a.flac", "b.flac")
        /** Its addresses. */
        val uris: List<String> = songs.map { track -> track.uri }
        /** The rows, which no holder holds: nothing can be found by address. */
        val rows: PackedTracks = (songs as PackedBacked).packed
        /** The signature both rows have. */
        val signature: Long = TrackSignatures.signatureOf(SIZE, WALKED_WHOLE_MS)
        /** A ledger that swept the first song under it. */
        val ledger: SweepLedger = SweepLedger.EMPTY.record(listOf(uris[0] to signature), emptyList()).ledger
        assertEquals(listOf(uris[1]), ledger.planOver(uris, rows, retryFailed = false).todo)
        assertEquals(uris.map { uri -> uri to signature }, signedSongs(uris, rows) { true })
    }

    /** A page's rows are read through the library index of each of its entries. */
    @Test
    fun aPageReadsTheFactsOfItsRows() {
        /** The library. */
        val built: BuiltLibrary = buildLibrary(listed("Album/a.flac", "Other/b.flac"))
        /** Its second page, as the screen and the sweep read it. */
        val page = PageTracks(items = built.pages.last().entries, uris = built.uris)
        assertEquals(walkedMeta("Other", "b.flac"), cacheMetasOf(page)(page.size - 1))
    }

    /** The songs of one unit are picked by their column, over the same rows. */
    @Test
    fun theSongsOfOneUnitArePickedFromTheRows() {
        /** The rows. */
        val list: PackedTracks = (listed("a.flac", "b.flac") as PackedBacked).packed
        assertEquals(2, rowsOfUnit(list, tree.toString()).size)
        assertEquals(0, rowsOfUnit(list, "content://another/tree/x").size)
    }
}
