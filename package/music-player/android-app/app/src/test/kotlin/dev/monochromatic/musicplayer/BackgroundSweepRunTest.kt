// Cases of the background sweep deciding from the media index mark whether the library needs a look: an unchanged
// folder lists nothing and opens neither the cache nor a music file, a picture that only moves the generation lists
// the media index once without walking, a new track is measured from the index, a failed file is not retried until
// the library changes, a cut-short or partial look leaves the mark unrecorded, a missing mark does nothing, and a
// newly chosen folder is looked at again.
// Every provider, authority, volume, name and time here is invented.

// What:     `package dev.monochromatic.musicplayer` places the cases beside `BackgroundSweepRun` and the stores it
//           reads.
// Why:      the run and its stores are module-internal, so the cases call them by short name.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.SweepLook
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Authority of the storage provider the media index covers. */
private const val STORAGE_AUTHORITY: String = "com.android.externalstorage.documents"

/** Whole-second modification time of the invented rows. */
private const val MODIFIED_SECONDS: Long = 1_700_000_000L

/** First media index generation used by the cases. */
private const val FIRST_GENERATION: Long = 11L

/** Second media index generation used by the cases. */
private const val SECOND_GENERATION: Long = 12L

/** Media index version text shared by the cases. */
private const val INDEX_VERSION: String = "v-invented"

/**
 * Documents provider that counts every folder walk query, so a case can prove the background run never walks.
 */
private class CountingDocumentsProvider : ContentProvider() {
    /** Number of child queries the folder walk made. */
    var queries: Int = 0

    /** Reports the provider ready; it holds no state to set up. */
    override fun onCreate(): Boolean = true

    /** Counts one walk query and returns no children. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queries += 1
        /** Columns of this query, in the order the provider must place them. */
        val columns: List<String> = projection?.toList().orEmpty()
        return MatrixCursor(columns.toTypedArray())
    }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the walk never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the walk never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the walk never makes. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Cases of the background sweep's mark-first decision. */
@RunWith(RobolectricTestRunner::class)
class BackgroundSweepRunTest {
    /** Application whose permissions and providers each case sets. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Context passed to the run. */
    private val context: Context = application

    /** Media store provider whose rows each case sets. */
    private lateinit var media: FolderIndexMediaProvider

    /** Documents provider that counts any folder walk query. */
    private lateinit var documents: CountingDocumentsProvider

    /** Media index mark the test hands to the run, or null for a provider that has no mark. */
    private var mark: MediaStoreMark? = MediaStoreMark(version = INDEX_VERSION, generation = FIRST_GENERATION)

    /** Number of media index mark reads. */
    private var markReads: Int = 0

    /** Ledger the test hands to the run and receives back from it. */
    private var ledger: SweepLedger = SweepLedger.EMPTY

    /** Number of ledger reads. */
    private var ledgerReads: Int = 0

    /** Number of ledger writes. */
    private var ledgerWrites: Int = 0

    /** URIs of the tracks the run registered as views, which opens the cache in production. */
    private val registered: MutableList<String> = mutableListOf()

    /** Wanted URI sets the run asked the peak cache for. */
    private val exactWanted: MutableList<Set<String>> = mutableListOf()

    /** URIs of the music files the run measured or opened. */
    private val measured: MutableList<String> = mutableListOf()

    /** URIs whose measurement fails, as a corrupt or unsupported file does. */
    private var failingUris: MutableSet<String> = mutableSetOf()

    /** URIs whose measurement is skipped, as one is while its card is leaving. */
    private var skippedUris: MutableSet<String> = mutableSetOf()

    /** File names the run reported as new failures. */
    private val failureReports: MutableList<String> = mutableListOf()

    /** Whether the folder may no longer be read by the time the run ends. */
    private var accessTaken: Boolean = false

    /** How often the run took a standing notice of undecodable files away. */
    private var withdrawals: Int = 0

    /** How often the run said that it needs the cache. */
    private var cacheNeeds: Int = 0

    /** Whether the worker reports itself stopped when the sweep ends. */
    private var stopped: Boolean = false

    /** Max tracks the worker may visit in this run. */
    private var maxTracks: Int = Int.MAX_VALUE

    /** Clears process-wide track stores and sets up both providers and permissions. */
    @Before
    fun setUp() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        LibraryRoot.clear(context)
        context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE).edit().clear().commit()
        File(context.filesDir, "sweep-ledger.bin").delete()
        shadowOf(application).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        media = Robolectric.setupContentProvider(FolderIndexMediaProvider::class.java, MediaStore.AUTHORITY)
        documents = Robolectric.setupContentProvider(CountingDocumentsProvider::class.java, STORAGE_AUTHORITY)
        mark = MediaStoreMark(version = INDEX_VERSION, generation = FIRST_GENERATION)
        markReads = 0
        ledger = SweepLedger.EMPTY
        ledgerReads = 0
        ledgerWrites = 0
        registered.clear()
        exactWanted.clear()
        measured.clear()
        failingUris = mutableSetOf()
        skippedUris = mutableSetOf()
        failureReports.clear()
        accessTaken = false
        withdrawals = 0
        cacheNeeds = 0
        stopped = false
        maxTracks = Int.MAX_VALUE
    }

    /** Restores the gate and preferences a case may leave behind. */
    @After
    fun tearDown() {
        ProcessStartCacheGate.resetForTests()
        LibraryRoot.clear(context)
        context.getSharedPreferences(SWEEP_LOOK_PREFS, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** Media index rows of one invented folder. */
    private fun rows(vararg names: String, relativePath: String = "Music/"): List<Map<String, Any?>> =
        names.map { name ->
            mapOf(
                MediaStore.Audio.Media.DISPLAY_NAME to name,
                MediaStore.Audio.Media.SIZE to 100L,
                MediaStore.Audio.Media.DATE_MODIFIED to MODIFIED_SECONDS,
                MediaStore.Audio.Media.RELATIVE_PATH to relativePath,
                MediaStore.Audio.Media.IS_PENDING to 0,
                MediaStore.MediaColumns.IS_TRASHED to 0,
            )
        }

    /** Tree URI of the invented music folder on the primary volume. */
    private fun folderTree(folder: String = "Music"): Uri =
        DocumentsContract.buildTreeDocumentUri(STORAGE_AUTHORITY, "primary:$folder")

    /** Saves [treeUri] as the held root and grants its persisted read permission. */
    private fun chooseFolder(treeUri: Uri) {
        LibraryRoot.save(context, treeUri)
        context.contentResolver.takePersistableUriPermission(treeUri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    /** Waits until [context]'s shadow records the persisted grant for [treeUri]. */
    private fun grantHeld(treeUri: Uri) {
        chooseFolder(treeUri)
    }

    /** Where the folder's levels belong for the run; private unless a case says otherwise. */
    private var folderPlace: MusicFolderPlace = MusicFolderPlace.PRIVATE

    /** Tracks the folder's file holds a whole measurement of. */
    private val measuredInFile: MutableSet<String> = mutableSetOf()

    /** URIs of the tracks the run showed the folder's file before measuring them. */
    private val shown: MutableList<String> = mutableListOf()

    /** Times the run asked for the folder's file to be written. */
    private var folderFlushes: Int = 0

    /** With 5,000 tracks an unchanged check ends at the mark: no listing, no music file, no write. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnchangedLargeLibraryOpensNoMusicFileAndWritesNothing() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows(*Array(5_000) { number -> number.toString() + ".flac" })
        folderPlace = MusicFolderPlace.FILE
        media.rows.indices.forEach { number -> measuredInFile.add(uriOf(tree, number.toString() + ".flac")) }
        assertEquals(BackgroundSweepResult.NOTHING_NEW, sweep())
        clearCounters()
        folderFlushes = 0
        /** Start of the timed run. */
        val started: Long = System.nanoTime()
        assertEquals(BackgroundSweepResult.SKIPPED_UNCHANGED, sweep())
        println("unchanged background check of 5000 tracks: " + (System.nanoTime() - started) / 1_000 + " us")
        assertEquals("no music file opened", 0, measured.size)
        assertEquals("nothing written", 0, folderFlushes)
    }

    /** A folder that holds its own levels is planned from its file, not from the ledger. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFolderFileIsTheOnlyRecordOfWhatIsMeasured() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac", "Two.flac")
        folderPlace = MusicFolderPlace.FILE
        measuredInFile.add(uriOf(tree, "One.flac"))
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals("only what the file lacks", listOf(uriOf(tree, "Two.flac")), measured)
        assertEquals("only that is asked of the provider", listOf(uriOf(tree, "Two.flac")), shown)
        assertEquals("no cache exact-peak lookup", 0, exactWanted.size)
        assertEquals("a level in the file is not noted as swept", 0, ledger.sweptCount)
        assertTrue("the run ends with a write", folderFlushes > 0)
    }

    /** With everything in the file the run ends without opening a music file. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFolderFileThatHoldsEveryLevelLeavesNothingToMeasure() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        folderPlace = MusicFolderPlace.FILE
        measuredInFile.add(uriOf(tree, "One.flac"))
        assertEquals(BackgroundSweepResult.NOTHING_NEW, sweep())
        assertEquals("no music file opened", 0, measured.size)
        assertEquals("nothing to write", 0, folderFlushes)
    }

    /** What a case looks at while the run measures one track. */
    private var whileMeasuring: (Track) -> Unit = {}

    /** A worker has no player's list: what the measuring asks by address comes from the run's own listing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theRunsOwnListAnswersForTheSongsItMeasures() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        /** The one song's address. */
        val one: String = uriOf(tree, "One.flac")
        /** What the measuring was told. */
        val told: MutableList<Pair<String?, Long>> = mutableListOf()
        whileMeasuring = { track ->
            told.add(TrackCacheMetadata.of(track.uri)?.name to TrackSignatures.of(track.uri))
        }
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        /** The signature of the row's size and time. */
        val signature: Long = TrackSignatures.signatureOf(sizeBytes = 100L, modifiedMs = MODIFIED_SECONDS * 1_000L)
        assertEquals(listOf<Pair<String?, Long>>("One.flac" to signature), told)
        assertEquals("the list is let go with the run", 0L, TrackSignatures.of(one))
        mark = MediaStoreMark(version = INDEX_VERSION, generation = FIRST_GENERATION + 1)
        assertEquals("the ledger holds that signature", BackgroundSweepResult.NOTHING_NEW, sweep())
    }

    /** Runs one background sweep with the case's counted seams. */
    private fun sweep(): BackgroundSweepResult = runBlocking {
        /** The run under test with every cache and file seam replaced by a counter. */
        val run = BackgroundSweepRun(
            context = context,
            maxTracks = maxTracks,
            stopped = { stopped },
            markOf = { _, _ ->
                markReads += 1
                mark
            },
            readLedger = {
                ledgerReads += 1
                SweepLedgerRead.Loaded(ledger = ledger)
            },
            writeLedger = { _, next ->
                ledgerWrites += 1
                ledger = next
            },
            registerViews = { _, tracks ->
                registered.addAll(tracks.map { track -> track.uri })
            },
            exactPeaks = { _, _, wanted ->
                exactWanted.add(wanted)
                emptySet()
            },
            measure = { _, track, _ ->
                measured.add(track.uri)
                whileMeasuring(track)
                when (track.uri) {
                    in skippedUris -> SweepOutcome.SKIPPED
                    in failingUris -> SweepOutcome.FAILED
                    else -> SweepOutcome.MEASURED
                }
            },
            viewLookupsDone = { _, _ -> },
            reportFailures = { _, names -> failureReports.addAll(names) },
            needCache = { cacheNeeds += 1 },
            accessTaken = { _ -> accessTaken },
            withdrawNotice = { _ -> withdrawals += 1 },
            placeOfFolder = { _, _ -> folderPlace },
            measuredInFolder = { _, uri -> uri in measuredInFile },
            showFiles = { _, _, tracks, _ -> shown.addAll(tracks.map { track -> track.uri }) },
            flushFolder = { _ -> folderFlushes += 1 },
        )
        run.run()
    }

    /** Resets the per-run counters while keeping the providers, mark and ledger as they are. */
    private fun clearCounters() {
        media.askedUris.clear()
        media.askedSelections.clear()
        documents.queries = 0
        markReads = 0
        ledgerReads = 0
        ledgerWrites = 0
        registered.clear()
        exactWanted.clear()
        measured.clear()
        failureReports.clear()
        accessTaken = false
        withdrawals = 0
        cacheNeeds = 0
    }

    /** The track URI the media index produces for [name] under [tree]. */
    private fun uriOf(tree: Uri, name: String, folder: String = "Music"): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:$folder/$name").toString()

    /** A look during which a card left is not noted as done: the next one measures what it passed over. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTrackSkippedForALeavingCardIsMeasuredByTheNextLook() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac", "Two.flac")
        skippedUris.add(uriOf(tree, "Two.flac"))
        sweep()
        skippedUris.clear()
        measured.clear()
        sweep()
        assertEquals("the index is unchanged and the track is still measured", listOf(uriOf(tree, "Two.flac")), measured)
    }

    /** An unchanged library ends without listing, opening a music file, the cache or even the ledger. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnchangedLibraryEndsWithoutListingAFileOrTheCache() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        clearCounters()
        assertEquals(BackgroundSweepResult.SKIPPED_UNCHANGED, sweep())
        assertEquals("no media index query", 0, media.askedUris.size)
        assertEquals("no folder walk query", 0, documents.queries)
        assertEquals("no music file opened", 0, measured.size)
        assertEquals("no cache registerViews", 0, registered.size)
        assertEquals("no cache exact-peak lookup", 0, exactWanted.size)
        assertEquals("no ledger read", 0, ledgerReads)
        assertEquals("no ledger write", 0, ledgerWrites)
        assertEquals("the run needs no cache", 0, cacheNeeds)
    }

    /** One new track lists the media index once, measures only that track and records the new mark. */
    @Test(timeout = CASE_LIMIT_MS)
    fun oneNewTrackListsTheIndexOnceAndMeasuresOnlyTheNewTrack() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        media.rows = rows("One.flac", "Two.flac")
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals("one media index query", 1, media.askedUris.size)
        assertEquals("no folder walk query", 0, documents.queries)
        assertEquals(listOf(uriOf(tree, "Two.flac")), measured)
        assertEquals(listOf(uriOf(tree, "One.flac"), uriOf(tree, "Two.flac")), registered)
        assertEquals("the cache was asked only for the new track", setOf(uriOf(tree, "Two.flac")), exactWanted.single())
        assertEquals("the new mark was written", SweepLook(tree.toString(), INDEX_VERSION, SECOND_GENERATION), storedLook(tree))
    }

    /** A picture added by another app moves the generation, but the index shows no new music: no walk, no measure. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPictureAddedByAnotherAppMovesTheMarkButTheIndexShowsNoNewMusic() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        clearCounters()
        assertEquals(BackgroundSweepResult.NOTHING_NEW, sweep())
        assertEquals("one media index query", 1, media.askedUris.size)
        assertEquals("no folder walk query", 0, documents.queries)
        assertEquals("no music file opened", 0, measured.size)
        assertEquals("no cache registerViews", 0, registered.size)
        assertEquals("the moved mark was recorded", SweepLook(tree.toString(), INDEX_VERSION, SECOND_GENERATION), storedLook(tree))
        clearCounters()
        assertEquals("the next run has nothing to do", BackgroundSweepResult.SKIPPED_UNCHANGED, sweep())
        assertEquals(0, media.askedUris.size)
    }

    /** A run whose sweep measured only part of the planned tracks records no mark, so the next run looks again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPartialRunRecordsNoMarkSoTheNextRunLooksAgain() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        media.rows = rows("One.flac", "A.flac", "B.flac")
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        maxTracks = 1
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_PARTIAL, sweep())
        assertEquals("the old mark stays after a partial look", SweepLook(tree.toString(), INDEX_VERSION, FIRST_GENERATION), storedLook(tree))
        maxTracks = Int.MAX_VALUE
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals("one media index query", 1, media.askedUris.size)
        assertEquals("the unfinished track was measured", listOf(uriOf(tree, "B.flac")), measured)
        assertEquals("the new mark is written after completion", SweepLook(tree.toString(), INDEX_VERSION, SECOND_GENERATION), storedLook(tree))
    }

    /** A worker that reports itself stopped after the sweep records no mark, so the next run lists again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRunCutShortRecordsNoMark() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        media.rows = rows("One.flac", "Two.flac")
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        stopped = true
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_PARTIAL, sweep())
        assertEquals("the old mark stays after a cut-short look", SweepLook(tree.toString(), INDEX_VERSION, FIRST_GENERATION), storedLook(tree))
        stopped = false
        clearCounters()
        assertEquals(BackgroundSweepResult.NOTHING_NEW, sweep())
        assertEquals("the next run lists the index again", 1, media.askedUris.size)
        assertEquals("the new mark is written once nothing is left", SweepLook(tree.toString(), INDEX_VERSION, SECOND_GENERATION), storedLook(tree))
    }

    /** A file that cannot be decoded is recorded failed and not retried by an unchanged or picture-moved run. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFileThatCannotBeDecodedIsNotRetriedUntilTheLibraryChanges() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac", "Bad.flac")
        failingUris = mutableSetOf(uriOf(tree, "Bad.flac"))
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals(listOf("Bad.flac"), failureReports)
        clearCounters()
        assertEquals("the unchanged run does nothing", BackgroundSweepResult.SKIPPED_UNCHANGED, sweep())
        assertEquals("no music file opened unchanged", 0, measured.size)
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        clearCounters()
        assertEquals(BackgroundSweepResult.NOTHING_NEW, sweep())
        assertEquals("the failed file is not retried by a picture-only change", emptyList<String>(), measured)
        media.rows = rows("One.flac", "Bad.flac", "New.flac")
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION + 1)
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals(
            "the new track and the earlier failure ride together as the ledger rules",
            setOf(uriOf(tree, "New.flac"), uriOf(tree, "Bad.flac")),
            measured.toSet(),
        )
        assertEquals("the failure is not reported twice", emptyList<String>(), failureReports)
    }

    /** Without a media index mark the background run lists nothing, so it cannot walk every fifteen minutes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun withoutAMarkNothingIsListedOrOpened() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        mark = null
        assertEquals(BackgroundSweepResult.SKIPPED_NO_MARK, sweep())
        assertEquals("no media index query", 0, media.askedUris.size)
        assertEquals("no folder walk query", 0, documents.queries)
        assertEquals("no music file opened", 0, measured.size)
        assertEquals("no cache registerViews", 0, registered.size)
        assertEquals("no ledger read", 0, ledgerReads)
        assertEquals("the run needs no cache", 0, cacheNeeds)
        assertNull("no mark is stored without one to store", storedLookRaw())
    }

    /** Without the audio permission the background run lists nothing and opens no cache. */
    @Test(timeout = CASE_LIMIT_MS)
    fun withoutTheAudioPermissionTheBackgroundRunDoesNothing() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        shadowOf(application).denyPermissions(Manifest.permission.READ_MEDIA_AUDIO)
        assertEquals(BackgroundSweepResult.SKIPPED_NO_PERMISSION, sweep())
        assertEquals(0, media.askedUris.size)
        assertEquals(0, documents.queries)
        assertEquals(0, measured.size)
        assertEquals(0, ledgerReads)
        assertEquals(0, cacheNeeds)
    }

    /** A listing without tracks, as a failed scan gives, is not recorded, so the next run looks again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aListingWithoutTracksIsNoLook() {
        /** Mark the listing started with. */
        val mark: MediaStoreMark = MediaStoreMark(version = INDEX_VERSION, generation = FIRST_GENERATION)
        writeSweepLook(context, folderKey = "content://invented/tree", mark = mark, trackCount = 0)
        assertNull("an empty listing leaves no record", storedLookRaw())
        writeSweepLook(context, folderKey = "content://invented/tree", mark = mark, trackCount = 1)
        assertEquals(SweepLook("content://invented/tree", INDEX_VERSION, FIRST_GENERATION), storedLookRaw())
    }

    /** An incomplete walk does not replace the stored complete look, even when it listed tracks. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anIncompleteWalkIsNoCompleteLook() {
        /** Mark of the earlier complete look. */
        val completeMark: MediaStoreMark = MediaStoreMark(version = INDEX_VERSION, generation = FIRST_GENERATION)
        /** Mark of the incomplete walk. */
        val incompleteMark: MediaStoreMark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        writeSweepLook(context, folderKey = "content://invented/tree", mark = completeMark, trackCount = 2)
        writeSweepLook(
            context,
            folderKey = "content://invented/tree",
            mark = incompleteMark,
            trackCount = 3,
            complete = false,
        )
        assertEquals(
            "the earlier complete look stays",
            SweepLook("content://invented/tree", INDEX_VERSION, FIRST_GENERATION),
            storedLookRaw(),
        )
    }

    /** A folder chosen anew is looked at again even when its mark equals the old folder's mark. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFolderChosenAnewIsLookedAtAgain() {
        /** First held folder tree URI. */
        val firstTree = folderTree("Music")
        grantHeld(firstTree)
        media.rows = rows("One.flac", relativePath = "Music/")
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        /** Newly chosen folder tree URI. */
        val secondTree = folderTree("Podcasts")
        grantHeld(secondTree)
        media.rows = rows("Talk.opus", relativePath = "Podcasts/")
        clearCounters()
        assertEquals(BackgroundSweepResult.SWEPT_COMPLETE, sweep())
        assertEquals("one media index query", 1, media.askedUris.size)
        assertEquals("no folder walk query", 0, documents.queries)
        assertEquals(listOf(uriOf(secondTree, "Talk.opus", folder = "Podcasts")), measured)
        assertTrue("the old folder's look is not taken for the new folder", cacheNeeds > 0)
        assertEquals(SweepLook(secondTree.toString(), INDEX_VERSION, FIRST_GENERATION), storedLook(secondTree))
    }

    /** The stored look of [treeUri], or null when none is stored. */
    private fun storedLook(treeUri: Uri): SweepLook? {
        /** Stored look for the last completed folder. */
        val look: SweepLook? = readSweepLook(context)
        assertTrue("the look is stored for the chosen folder", look != null && look.folderKey == treeUri.toString())
        return look
    }

    /** The raw stored look, whatever folder it names. */
    private fun storedLookRaw(): SweepLook? = readSweepLook(context)

    private companion object {
        /** Longest run of one case in milliseconds, so a hung run fails instead of stalling the suite. */
        const val CASE_LIMIT_MS: Long = 20_000L

        /** Preference file the look store writes. */
        const val SWEEP_LOOK_PREFS: String = "sweep_look"
    }

    /** A run that ends with the folder no longer readable holds nothing against a file and says nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRunThatLostAccessNotesAndReportsNoFailure() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac", "Two.flac")
        failingUris.add(uriOf(tree, "One.flac"))
        accessTaken = true
        sweep()
        assertEquals(emptyList<String>(), failureReports)
        assertEquals(0, ledger.failedCount)
    }

    /** Once no file is known as undecodable, a notice that says so is taken away; while one is, it stays. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aNoticeGoesOnceNoFileIsKnownAsUndecodable() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        failingUris.add(uriOf(tree, "One.flac"))
        sweep()
        assertEquals(0, withdrawals)
        failingUris.clear()
        ledger = SweepLedger.EMPTY
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        sweep()
        assertEquals(1, withdrawals)
    }

    /** In a folder with its own file, a failed file that is measured later stops counting as one. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFailureMeasuredLaterGoesFromTheLedgerOfAFolderFile() {
        /** Held folder tree URI. */
        val tree = folderTree()
        grantHeld(tree)
        media.rows = rows("One.flac")
        folderPlace = MusicFolderPlace.FILE
        failingUris.add(uriOf(tree, "One.flac"))
        sweep()
        assertEquals(1, ledger.failedCount)
        measuredInFile.add(uriOf(tree, "One.flac"))
        mark = MediaStoreMark(version = INDEX_VERSION, generation = SECOND_GENERATION)
        sweep()
        assertEquals(0, ledger.failedCount)
        assertEquals("a level in the file is not noted as swept", 0, ledger.sweptCount)
    }
}
