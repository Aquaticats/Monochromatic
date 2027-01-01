// How the Search index is fed: in batches read by position from the list the caller holds, with no list of all
// paths or addresses made, answering from the old library until the new one is whole, and every hit naming the
// address of the track it shows, whatever order the player's list has by then.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Longest wait for an answer or a latch, in seconds. */
private const val WAIT_SECONDS: Long = 30L

/** Tracks of the cases that need more than two batches. */
private val MANY: Int = SEARCH_INTAKE_BATCH * 2 + SEARCH_INTAKE_BATCH / 2

/** The beginning of the line the service logs for each batch. */
private const val BATCH_LINE: String = "search fed a batch of "

/** A list that is no list to Kotlin: it only answers by position, and counts what is asked. */
private class CountedTracks(override val size: Int, private val onPath: (Int) -> Unit = {}) : PathsAndAddresses {
    val pathsAsked = AtomicInteger()
    val addressesAsked = AtomicInteger()

    override fun pathAt(position: Int): String {
        pathsAsked.incrementAndGet()
        onPath(position)
        return "Artist/Track %06d.flac".format(position)
    }

    override fun uriAt(position: Int): String {
        addressesAsked.incrementAndGet()
        return "u$position"
    }
}

/** Asks [text] and returns the first answer to it. */
private fun SearchService.answerTo(answers: LinkedBlockingQueue<SearchAnswer>, text: String): SearchAnswer {
    val sequence = query(text)
    while (true) {
        val answer = answers.poll(WAIT_SECONDS, TimeUnit.SECONDS) ?: error("no answer to $text in time")
        if (answer.sequence == sequence && !answer.refresh) return answer
    }
}

/** The track rows of an answer. */
private fun SearchAnswer.trackRows(): List<SearchResult> =
    ((state as? SearchState.Results)?.items ?: emptyList()).filter { it.kind == SearchResultKind.TRACK }

// Robolectric: a scan packs addresses ending in a number through Android's own `Uri`, which the plain JVM stubs.
@RunWith(RobolectricTestRunner::class)
class SearchIntakeTest {
    /** Feeding reads each path once, in batches, and no address; an answer reads the addresses of its rows only. */
    @Test
    fun feedingMakesNoListOfAllPathsOrAddresses() {
        val answers = LinkedBlockingQueue<SearchAnswer>()
        val logs = CopyOnWriteArrayList<String>()
        // A service for each way, so no refresh of an earlier query reads addresses of this way's list.
        for (appended in listOf(false, true)) {
            SearchService(deliver = { answers.put(it) }, logger = { logs.add(it) }).use { service ->
                logs.clear()
                answers.clear()
                val tracks = CountedTracks(MANY)
                if (appended) {
                    val generation = service.replaceLibrary(AppendedPathsAndAddresses())
                    assertTrue(service.append(generation, tracks))
                } else {
                    service.replaceLibrary(tracks)
                }
                assertEquals(MANY, tracks.pathsAsked.get())
                assertEquals("no address is read while feeding", 0, tracks.addressesAsked.get())
                val batches = logs.filter { it.startsWith(BATCH_LINE) }.map { it.removePrefix(BATCH_LINE).toInt() }
                assertEquals(MANY, batches.sum())
                assertTrue("batches $batches", batches.all { it <= SEARCH_INTAKE_BATCH })
                val rows = service.answerTo(answers, "track 01234").trackRows()
                assertTrue(rows.isNotEmpty())
                assertEquals("one address for each row shown", rows.size, tracks.addressesAsked.get())
                rows.forEach { row -> assertEquals("u${row.indexInLibrary}", row.trackUri) }
            }
        }
    }

    /**
     * While a new library is being fed, a query is answered whole from the old one, with the old list's addresses;
     * afterwards from the new one, though the same titles stand at other positions there.
     */
    @Test
    fun aQueryDuringTheFeedIsAnsweredFromTheOldLibrary() {
        val answers = LinkedBlockingQueue<SearchAnswer>()
        SearchService(deliver = { answers.put(it) }).use { service ->
            service.replaceLibrary(listOf("A/alpha.flac", "A/omega.flac"), listOf("old-alpha", "old-omega"))
            val reached = CountDownLatch(1)
            val release = CountDownLatch(1)
            val names = List(MANY) { if (it == 0) "A/omega.flac" else if (it == 1) "A/alpha.flac" else "B/$it.flac" }
            val uris = List(MANY) { if (it == 0) "new-omega" else if (it == 1) "new-alpha" else "u$it" }
            val next = object : PathsAndAddresses {
                override val size: Int = MANY
                override fun pathAt(position: Int): String {
                    if (position == SEARCH_INTAKE_BATCH) {
                        reached.countDown()
                        check(release.await(WAIT_SECONDS, TimeUnit.SECONDS)) { "not released" }
                    }
                    return names[position]
                }
                override fun uriAt(position: Int): String = uris[position]
            }
            val builder = Executors.newSingleThreadExecutor()
            try {
                val feeding = builder.submit { service.replaceLibrary(next) }
                assertTrue(reached.await(WAIT_SECONDS, TimeUnit.SECONDS))
                val during = service.answerTo(answers, "alpha")
                assertEquals(2, during.knownTracks)
                assertEquals(listOf("old-alpha"), during.trackRows().map { it.trackUri })
                release.countDown()
                feeding.get(WAIT_SECONDS, TimeUnit.SECONDS)
                val after = service.answerTo(answers, "alpha")
                assertEquals(MANY, after.knownTracks)
                assertEquals(listOf("new-alpha"), after.trackRows().map { it.trackUri })
            } finally {
                release.countDown()
                builder.shutdown()
            }
        }
    }

    /**
     * A scan finds tracks in an order that is not the player's, and its shared folders shrink as it goes. While it
     * runs and after it, every hit carries the address of the track it names, and the answers are those of the
     * whole list.
     */
    @Test
    fun aHitOpensTheTrackItNamesDuringAndAfterAScan() {
        val batches: List<List<Track>> = listOf(
            listOf("Music/Rock/Deep/zulu.flac", "Music/Rock/Deep/yankee.flac"),
            listOf("Music/Rock/xray.flac"),
            listOf("Music/Pop/whiskey.flac", "Music/Pop/yankee.flac"),
            listOf("Other/alpha.flac"),
        ).map { paths -> paths.map { path -> Track(uri = "content://x/$path", displayPath = path) } }
        val answers = LinkedBlockingQueue<SearchAnswer>()
        SearchService(deliver = { answers.put(it) }).use { service ->
            val executor = Executors.newSingleThreadScheduledExecutor()
            val installed = CountDownLatch(1)
            val ingest = LibraryIngest(
                feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
                install = { installed.countDown(); true },
                executor = executor,
                minIntervalNanos = 0L,
            )
            val found = ArrayList<Track>()
            for (batch in batches) {
                ingest.accept(batch)
                found.addAll(batch)
                waitUntilBlocking("the batch to be shown", TimeUnit.SECONDS.toMillis(WAIT_SECONDS)) {
                    ingest.shown == found.size && service.trackCount == found.size
                }
                assertHitsNameTheirTracks(service, answers, found)
            }
            val final = ingest.finish()
            ingest.complete(final)
            assertHitsNameTheirTracks(service, answers, found)
        }
    }

    /**
     * Songs with one path and several addresses, found in different batches of a scan: after it, each hit still
     * carries the address of the song found at its place in the index, which the player opens it by.
     */
    @Test
    fun eachTwinOfAScanOpensItsOwnSong() {
        val twin = "Music/Twin/song.flac"
        val batches: List<List<Track>> = listOf(
            listOf(Track("content://first/1", twin), Track("content://first/a", "Music/Zed/last.flac")),
            listOf(Track("content://second/2", twin)),
            listOf(Track("content://third/a", "Music/Abba/early.flac"), Track("content://third/3", twin)),
        )
        val found: List<Track> = batches.flatten()
        val answers = LinkedBlockingQueue<SearchAnswer>()
        SearchService(deliver = { answers.put(it) }).use { service ->
            val executor = Executors.newSingleThreadScheduledExecutor()
            val ingest = LibraryIngest(
                feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
                install = { true },
                executor = executor,
                minIntervalNanos = 0L,
            )
            var accepted = 0
            for (batch in batches) {
                ingest.accept(batch)
                accepted += batch.size
                waitUntilBlocking("the batch to be shown", TimeUnit.SECONDS.toMillis(WAIT_SECONDS)) {
                    ingest.shown == accepted && service.trackCount == accepted
                }
            }
            ingest.complete(ingest.finish())
            val rows = service.answerTo(answers, "song").trackRows()
            assertEquals(3, rows.size)
            for (row in rows) {
                assertEquals("hit at ${row.indexInLibrary}", found[row.indexInLibrary!!].uri, row.trackUri)
            }
        }
    }

    /** Equal paths keep the order found, which is how the sorted list holds them. */
    @Test
    fun placesFollowPathOrderAndTheOrderFoundForEqualPaths() {
        val found = listOf("b", "a", "b", "a").mapIndexed { index, path -> Track(uri = "u$index", displayPath = path) }
        SearchService(deliver = {}).use { service ->
            val executor = Executors.newSingleThreadScheduledExecutor()
            val ingest = LibraryIngest(
                feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
                install = { true },
                executor = executor,
            )
            ingest.accept(found)
            val final = ingest.finish()
            ingest.cancel()
            assertEquals(listOf("u1", "u3", "u0", "u2"), final.built.uris.toList())
            assertEquals(found.map { it.uri }, List(found.size) { final.inFoundOrder.uriAt(it) })
        }
    }

    private fun assertHitsNameTheirTracks(
        service: SearchService,
        answers: LinkedBlockingQueue<SearchAnswer>,
        found: List<Track>,
    ) {
        for (query in listOf("zulu", "yankee", "xray", "whiskey", "alpha", "rock", "music")) {
            val answer = service.answerTo(answers, query)
            for (row in answer.trackRows()) {
                val opened = row.trackUri!!.removePrefix("content://x/")
                assertEquals("title of $opened", row.name, opened.substringAfterLast('/').removeSuffix(".flac"))
                assertTrue("folder of $opened", opened.substringBeforeLast('/').endsWith(row.parentContext.orEmpty()))
            }
            val strip = found.map { it.displayPath.split('/').first() }.distinct().size == 1
            if (!strip) {
                assertEquals("answer for $query", searchLibrary(query, found, true), answer.state)
            }
        }
    }
}
