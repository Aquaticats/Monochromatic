// The heap the app holds for a library, on the app's own way there: listed, its levels reported, then measured.

// What:     `package ...` is this folder's namespace.
// Why:      The test reads internal declarations of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the listed library. */
private const val SONGS: Int = 100_000

/** Songs whose levels arrive in one answer. */
private const val ANSWERED_AT_ONCE: Int = 512

/** Bytes a song the listed library may hold; an address kept as a string is over a hundred on top. */
private const val LISTED_CEILING: Long = 140L

/** Bytes a song more that knowing every level may hold; an entry kept for each song is over two hundred. */
private const val LEVELS_CEILING: Long = 60L

/** Bytes a song more that a begun measuring may hold: its plan; a second listing of the folder is over 90 on top. */
private const val MEASURING_CEILING: Long = 40L

/** No state of the app's way holds an object for every song. */
@RunWith(RobolectricTestRunner::class)
class LibraryAsTheAppHoldsItHeapTest {
    private val application: Application = ApplicationProvider.getApplicationContext()
    private val tree: Uri = listedTree()

    @Before
    fun choose() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    /** Every level of [list], answered a run at a time, as the folder's file and the sweep tell them. */
    private fun answerLevels(known: MusicFolderKnownLevels, list: PackedTracks) {
        for (from in 0 until list.size step ANSWERED_AT_ONCE) {
            val answered: Map<String, KnownTrack> = (from until minOf(from + ANSWERED_AT_ONCE, list.size)).associate { at ->
                list.uriAt(at) to KnownTrack(gain = 1f, kind = 1, peak = 1f, seconds = 1.0)
            }
            known.answered("folder", answered, emptyList(), looked = false, failed = false, worked = true)
        }
    }

    /** Live bytes a measuring holds at its first song, over what was held before it. */
    private fun heldByABegunMeasuring(known: MusicFolderKnownLevels): Long {
        val before: Long = liveHeapBytes()
        var atFirst = 0L
        var stop = false
        val run = BackgroundSweepRun(
            context = application,
            stopped = { stop },
            markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) },
            heldList = { _ -> known.listHeld() },
            readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
            writeLedger = { _, _ -> },
            placeOfFolder = { _, _ -> MusicFolderPlace.PRIVATE },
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
        assertTrue("the measuring reached its first song", atFirst != 0L)
        return atFirst
    }

    @Test
    fun aListedLibraryItsLevelsAndItsMeasuringEachStayUnderTheirCeiling() {
        val empty: Long = liveHeapBytes()
        val scanned: ListedScan = scanTheIndexedFolder()
        // The test's own holds of the listing go: the player keeps what it keeps.
        scanned.answer = null
        scanned.library = null
        val listed: Long = liveHeapBytes()

        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        known.switched("folder")
        val list: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(list)
        answerLevels(known, list)
        val levelled: Long = liveHeapBytes()

        val measuring: Long = heldByABegunMeasuring(known) / SONGS

        val listedPerSong: Long = (listed - empty) / SONGS
        val levelsPerSong: Long = (levelled - listed) / SONGS
        println("bytes a song over the listed $listedPerSong, levels $levelsPerSong, measuring $measuring")
        assertTrue("listed holds $listedPerSong bytes a song", listedPerSong <= LISTED_CEILING)
        assertTrue("levels hold $levelsPerSong bytes a song", levelsPerSong <= LEVELS_CEILING)
        assertTrue("measuring holds $measuring bytes a song", measuring <= MEASURING_CEILING)
        assertTrue("the levels are known", known.trackOf(list.uriAt(0))?.gain != null)
        scanned.search.close()
    }
}
