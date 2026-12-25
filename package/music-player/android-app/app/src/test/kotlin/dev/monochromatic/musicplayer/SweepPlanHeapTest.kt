package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Songs of the first measuring that is planned and begun. */
private const val SONGS: Int = 100_000

/**
 * Bytes a song a planned run may hold beside the list: a place in the plan, a mark for its outcome
 * and the list's index by address, each a few bytes, where one address as a string is over a hundred.
 */
private const val PLAN_BYTES_PER_SONG: Long = 40L

/** A run's first measuring holds no object for every song. */
@RunWith(RobolectricTestRunner::class)
class SweepPlanHeapTest {
    private val application: Application = ApplicationProvider.getApplicationContext()
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    @Before
    fun choose() {
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        shadowOf(application).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
    }

    private fun listed(): List<Track> {
        val builder = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            val path = "Artist %04d/%07d.flac".format(song / 100, song)
            builder.add(
                uri = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString(),
                displayPath = path,
                sizeBytes = 1_000L + song,
                modifiedMs = 1_700_000_000_000L,
                unit = tree.toString(),
            )
        }
        return LibraryRows(builder.snapshot())
    }

    /** Live bytes a first measuring holds at its first song, over what the listed songs hold. */
    private fun heldAtTheFirstSong(place: MusicFolderPlace): Long {
        val library: List<Track> = listed()
        val before: Long = liveHeapBytes()
        var atFirst = 0L
        var stop = false
        val run = BackgroundSweepRun(
            context = application,
            stopped = { stop },
            markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) },
            listIndex = { _, _, _ -> library },
            readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
            writeLedger = { _, _ -> },
            placeOfFolder = { _, _ -> place },
            measuredInFolder = { _, _ -> false },
            showFiles = { _, _, _, _ -> },
            flushFolder = { _ -> },
            registerViews = { _, _ -> },
            exactPeaks = { _, _, _ -> emptySet() },
            measure = { _, _, _ ->
                if (atFirst == 0L) {
                    atFirst = liveHeapBytes() - before
                    stop = true
                }
                SweepOutcome.SKIPPED
            },
            viewLookupsDone = { _, _ -> },
            reportFailures = { _, _ -> },
            needCache = {},
            accessTaken = { _ -> false },
            withdrawNotice = { _ -> },
        )
        runBlocking { run.run() }
        assertTrue("the run reached its first song", atFirst != 0L)
        println("sweep plan of $SONGS songs, $place: $atFirst bytes over the list")
        return atFirst
    }

    @Test
    fun aFirstMeasuringKeptPrivatelyHoldsNoStringForEverySong() {
        val held: Long = heldAtTheFirstSong(MusicFolderPlace.PRIVATE)
        assertTrue("held $held bytes", held < SONGS * PLAN_BYTES_PER_SONG)
    }

    @Test
    fun aFirstMeasuringIntoTheFolderHoldsNoStringForEverySong() {
        val held: Long = heldAtTheFirstSong(MusicFolderPlace.FILE)
        assertTrue("held $held bytes", held < SONGS * PLAN_BYTES_PER_SONG)
    }
}
