// The heap the app holds on its whole way at a million songs: listed, installed, taken in by Search, shuffled,
// the folder's file read, walked and measured, and then listed again while the first list plays.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.SearchAnswer
import dev.monochromatic.musicplayer.core.SearchService
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the library. */
private const val SONGS: Int = 1_000_000

/** Bytes of Java heap the phone gives the app, without `largeHeap`. */
private const val PHONE_HEAP_BYTES: Long = 256L * 1024L * 1024L

/** Bytes a song the whole way may hold at the most while one list is installed. */
private const val PEAK_CEILING: Long = 140L

/** Bytes a song the app may rest in with everything read. */
private const val SETTLED_CEILING: Long = 125L

/** Bytes a song while a list of wholly different songs is taken in as the first still plays. */
private const val SECOND_LIST_CEILING: Long = 215L

/**
 * Bytes a song of a queue of a million that publishing the media session's rows may add: the queue's own cursor, not a
 * row a song.
 */
private const val PUBLISHED_CEILING: Long = 10L

/** How many levels apart the ones looked up are. */
private const val LOOKED_UP_EVERY: Int = 99_991

/** Environment variable that enables the address-list measurement. */
private const val SEARCH_LIST_MEASURE_ENV: String = "MUSIC_PLAYER_SEARCH_LIST_MEASURE"

/** Environment variable naming the file that receives the measurement lines. */
private const val SEARCH_LIST_MEASURE_OUT: String = "MUSIC_PLAYER_SEARCH_LIST_MEASURE_OUT"

/** Library sizes the address-list measurement compares. */
private val SEARCH_LIST_MEASURE_SIZES: List<Int> = listOf(100, 100_000, 1_000_000)

/** Rounds of alternating old and new arms at each size. */
private const val SEARCH_LIST_MEASURE_REPEATS: Int = 3

/** The one-letter query whose time to the hits is measured. */
private const val SEARCH_LIST_MEASURE_QUERY: String = "t"

/** Longest wait for one search answer in the measurement, in seconds. */
private const val SEARCH_LIST_MEASURE_WAIT_SECONDS: Long = 120L

/** A million songs stay within the heap the phone gives, on the way of a start with a kept folder. */
@RunWith(RobolectricTestRunner::class)
class MillionSongsHeapTest {
    private val application: Application = ApplicationProvider.getApplicationContext()

    @Before
    fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
    }

    @Test
    fun theWholeWayAtAMillion() {
        val tree: Uri = listedTree()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val states = States("a million", SONGS)
        val scanned: ListedScan = scanTheIndexedFolder()
        scanned.answer = null
        scanned.library = null
        var listed: PackedTracks? = scanned.controller.listedRows()!!.packedRows()!!
        assertEquals(SONGS, listed!!.size)
        states.settled("listed and installed")

        SearchService(deliver = {}).use { search ->
            search.replaceLibrary(listed!!)
            assertEquals(SONGS, search.trackCount)
            states.settled("search has taken the list in")
            scanned.controller.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
            states.settled("shuffled over all")

            val known = MusicFolderKnownLevels(later = { action -> action() })
            known.changed = { uris -> MeasureInvalidation.report(uris) }
            val native = AnsweringNative()
            val owner: MusicFolderOwner = heapTestOwner(application, native, known, states, NoHeldLists)
            owner.follow { tree.toString() }
            known.adopt(listed)
            val rows: PackedTracks = listed!!
            native.opens(SONGS, rows::pathAt, rows::sizeBytesAt, rows::modifiedMsAt) { run ->
                // Before the last run completes the list, the owner holds nearly all of its rows beside the installed.
                if (run == keptListRunCount(SONGS) - 2) {
                    states.between("all runs of the kept list but the last are in")
                }
            }
            states.settled("kept list read")
            var walk: FolderWalkResult? = walkOver(listed!!, tree)
            states.between("the walk's answer is held")
            owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
            walk = null
            native.answer(::lookedAnswer)
            states.settled("levels known")
            for (song in 0 until SONGS step LOOKED_UP_EVERY) {
                assertEquals(if (song % 2 == 0) 0.5f else null, known.trackOf(listed!!.uriAt(song))?.gain)
            }
            /** Addresses the foreground sweep holds while it measures; the view makes no string for a song. */
            val sweepAddresses: List<String> = sweepAddressesOf(LibraryRows(listed!!))
            measureTheFirst(
                application,
                known,
                atListed = { states.between("the sweep has listed the index") },
            ) { states.settled("measuring") }
            /** Keeps the sweep's addresses alive through the measuring state, as the service holds them. */
            assertEquals(listed!!.uriAt(0), sweepAddresses[0])
            assertEquals(SONGS, sweepAddresses.size)

            // A rescan of the folder as it was, while the list plays.
            walk = walkOver(listed!!, tree)
            states.between("the rescan's answer is held")
            owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
            walk = null
            native.answer(::lookedAnswer)
            val settled: Long = states.settled("rescanned")
            val peak: Long = states.peak

            // The worst case: another million songs listed while these still play.
            installListing(SONGS until 2 * SONGS)
            listed = null
            scanListing(into = scanned) { onBatch ->
                val anew: List<Track> = FolderIndexSource.query(application, tree)!!
                states.between("a second list is in hand beside the first")
                onBatch(anew)
                anew
            }.also { again ->
                again.answer = null
                again.library = null
            }
            states.settled("the second list in the first one's place")

            println("a million: highest $peak, settled $settled, with a second list ${states.peak} bytes a song")
            assertTrue("${peak * SONGS} bytes at once", peak * SONGS < PHONE_HEAP_BYTES)
            assertTrue("a million held $peak bytes a song at once", peak <= PEAK_CEILING)
            assertTrue("a million rests in $settled bytes a song", settled <= SETTLED_CEILING)
            assertTrue("a second list made ${states.peak} bytes a song", states.peak <= SECOND_LIST_CEILING)
            owner.follow { null }
        }
        scanned.search.close()
    }

    /**
     * A queue of a million songs (one page of a million, in order), at rest and with the media session's part of it
     * published: decision D169. The list is built here rather than listed, so that one page holds it all.
     */
    @Test
    fun aQueueOfAMillionIsPublishedAsItsPart() {
        /** Loads nothing: only the queue matters here. */
        val controller = PlayerController(FakeAudioEngine())
        /** The list being packed, a row at a time, so that no list of `Track` objects exists. */
        val packing = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            packing.add(
                uri = "content://invented/$song",
                displayPath = "Big/song %07d.flac".format(song),
                sizeBytes = 1L,
                modifiedMs = 1L,
                unit = "unit",
            )
        }
        controller.openLibrary(LibraryRows(packing.snapshot()))
        controller.selectIndex(SONGS / 2)
        assertEquals("the queue is the whole page", SONGS / 2, controller.currentScopeIndex())
        /** Heap counted from here, with the list and the queue already there. */
        val states = States("a queue of a million", SONGS)
        /** The player the media session would read. */
        val player = BrainPlayer(controller, Looper.getMainLooper())
        /** Rows it publishes; reading the count makes it build them. */
        val published: Int = player.mediaItemCount
        /** What publishing added, in bytes a song of the queue. */
        val added: Long = states.settled("the part published")
        println("a queue of a million: $published rows, $added bytes a song added")
        assertEquals(1_000, published)
        assertTrue("publishing added $added bytes a song", added <= PUBLISHED_CEILING)
    }

    /** Asks one query and returns its answer and time from the typed letter to it, in milliseconds. */
    private fun timedSearch(
        service: SearchService,
        answers: LinkedBlockingQueue<SearchAnswer>,
        query: String,
    ): Pair<SearchAnswer, Double> {
        val started = System.nanoTime()
        val sequence = service.query(query)
        while (true) {
            val answer = answers.poll(SEARCH_LIST_MEASURE_WAIT_SECONDS, TimeUnit.SECONDS)
                ?: error("no answer to $query in time")
            if (answer.sequence == sequence && !answer.refresh) {
                return answer to (System.nanoTime() - started) / 1_000_000.0
            }
        }
    }

    /**
     * When enabled, compares the old sweep address list and the packed list's view at three sizes: the bytes each
     * holds, and the time from a typed letter to the hits while each arm stands, taking turns in the same run.
     */
    @Test
    fun measuresTheSweepAddressListAndSearchAtThreeSizes() {
        assumeTrue(System.getenv(SEARCH_LIST_MEASURE_ENV) == "1")
        val out = System.getenv(SEARCH_LIST_MEASURE_OUT) ?: error("$SEARCH_LIST_MEASURE_OUT is unset")
        val lines = ArrayList<String>()
        for (count in SEARCH_LIST_MEASURE_SIZES) {
            val builder = PackedTracksBuilder()
            for (song in 0 until count) {
                val path = "Artist %04d/Album %02d/Track %07d.flac".format(song / 1000, (song / 100) % 10, song)
                builder.add(
                    uri = "content://media/external/audio/media/$song",
                    displayPath = path,
                    sizeBytes = 1_000L + song,
                    modifiedMs = 1_700_000_000_000L,
                    unit = "external_primary",
                )
            }
            val packed: PackedTracks = builder.snapshot()
            val baseline: Long = liveHeapBytes()
            var oldList: List<String>? = List(count) { at -> packed.uriAt(at) }
            val beforeBytes: Long = liveHeapBytes() - baseline
            assertTrue("the old list holds every address", oldList?.size == count)
            oldList = null
            liveHeapBytes()
            val view: List<String> = sweepAddressesOf(LibraryRows(packed))
            val afterBytes: Long = liveHeapBytes() - baseline
            lines.add(
                ("size=%d address_list_before_bytes=%d address_list_after_bytes=%d " +
                    "before_per_song=%.2f after_per_song=%.2f").format(
                    count,
                    beforeBytes,
                    afterBytes,
                    beforeBytes.toDouble() / count,
                    afterBytes.toDouble() / count,
                ),
            )
            assertTrue("the view answers every address", view.size == count)
            val answers = LinkedBlockingQueue<SearchAnswer>()
            SearchService(deliver = { answer -> answers.put(answer) }).use { service ->
                service.replaceLibrary(packed)
                assertTrue(service.trackCount == count)
                var oldState = ""
                var newState = ""
                for (round in 0 until SEARCH_LIST_MEASURE_REPEATS) {
                    val oldFirst = round % 2 == 0
                    var oldMillis = 0.0
                    var newMillis = 0.0
                    var oldHits = 0
                    var newHits = 0
                    for (old in if (oldFirst) listOf(true, false) else listOf(false, true)) {
                        var kept: List<String>? = if (old) List(count) { at -> packed.uriAt(at) } else null
                        if (!old) {
                            liveHeapBytes()
                        }
                        val (answer, millis) = timedSearch(service, answers, SEARCH_LIST_MEASURE_QUERY)
                        val state = answer.state
                        val hits = (state as? SearchState.Results)?.items?.size ?: 0
                        val stateText = state.toString()
                        if (old) {
                            oldMillis = millis
                            oldHits = hits
                            oldState = stateText
                        } else {
                            newMillis = millis
                            newHits = hits
                            newState = stateText
                        }
                        assertTrue("the arm's list stays live during its query", kept == null || kept.size == count)
                        kept = null
                    }
                    assertTrue("the two arms give the same hits", oldHits == newHits)
                    if (oldState.isNotEmpty() && newState.isNotEmpty()) {
                        assertTrue("the two arms give the same answer", oldState == newState)
                    }
                    lines.add(
                        ("size=%d round=%d order=%s search_before_ms=%.3f search_after_ms=%.3f " +
                            "hits_before=%d hits_after=%d").format(
                            count,
                            round,
                            if (oldFirst) "before-after" else "after-before",
                            oldMillis,
                            newMillis,
                            oldHits,
                            newHits,
                        ),
                    )
                }
            }
            System.gc()
        }
        java.io.File(out).appendText(lines.joinToString("\n") + "\n")
    }
}
