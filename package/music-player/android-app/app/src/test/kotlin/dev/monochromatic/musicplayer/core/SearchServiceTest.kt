// D111 on the JVM: Search answers while a deliberately slow scan keeps appending tracks in small batches. Typed
// queries get results for the tracks already known, the open query refreshes in place as batches land, and the final
// answer equals the old matcher's. Keystroke and write-lock times are printed, never asserted, because D111 names no
// numeric target.

// What:     `package ...core` places the cases beside the service.
// Why:      They drive the service with real threads and latches.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.core

import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Tracks per scan batch, as the sources emit them. */
private const val SCAN_BATCH: Int = 128

/** Longest wait for any one answer in these cases. */
private const val ANSWER_WAIT_SECONDS: Long = 30L

/** Rounds of the four typed queries sent while the scan is held at its latch. */
private const val TYPED_ROUNDS: Int = 2

/** Collects the answers a service delivers, in order. */
private class Inbox {
    /** Answers in delivery order. */
    val answers = LinkedBlockingQueue<SearchAnswer>()

    /** Number of refresh answers that [until] and [next] have taken so far. */
    var refreshesTaken: Int = 0

    /** Takes the next answer or fails the case after the wait. */
    fun next(): SearchAnswer {
        val answer = answers.poll(ANSWER_WAIT_SECONDS, TimeUnit.SECONDS) ?: error("no answer in time")
        if (answer.refresh) refreshesTaken += 1
        return answer
    }

    /** Takes answers until one satisfies [wanted]. */
    fun until(wanted: (SearchAnswer) -> Boolean): SearchAnswer {
        while (true) {
            val answer = next()
            if (wanted(answer)) return answer
        }
    }
}

/** Verifies the service answers during ingest (D111) and agrees with the old matcher at rest. */
class SearchServiceTest {
    /** A query is answered from the tracks known, then re-answered in place when more arrive. */
    @Test
    fun anOpenQueryRefreshesWhenTracksArrive() {
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }, refreshIntervalMillis = 10L).use { service ->
            val generation = service.generation
            service.append(generation, listOf("Artist/Camellia - one.flac"), listOf("u1"))
            val first = run {
                service.query("cam")
                inbox.until { !it.refresh }
            }
            assertEquals(1, (first.state as SearchState.Results).items.size)
            assertEquals(1, first.knownTracks)
            service.append(generation, listOf("Artist/Camellia - two.flac"), listOf("u2"))
            val refreshed = inbox.until { it.refresh && it.knownTracks == 2 }
            assertEquals(first.sequence, refreshed.sequence)
            assertEquals(2, (refreshed.state as SearchState.Results).items.size)
            assertFalse(refreshed.complete)
            service.setComplete(true)
            assertTrue(inbox.until { it.complete }.complete)
        }
    }

    /** A feeder of a replaced library is refused, and the new library answers. */
    @Test
    fun replacingTheLibraryRefusesTheOldFeeder() {
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }).use { service ->
            val old = service.generation
            service.append(old, listOf("A/one.flac"), null)
            val fresh = service.replaceLibrary(listOf("B/two.flac"), listOf("u"))
            assertFalse(service.append(old, listOf("A/late.flac"), null))
            service.query("two")
            val answer = inbox.until { !it.refresh }
            assertEquals(fresh, answer.generation)
            assertEquals(1, (answer.state as SearchState.Results).items.size)
            assertEquals("u", (answer.state as SearchState.Results).items[0].trackUri)
        }
    }

    /** A stale path swap is refused, and a changed title rebuilds the library while keeping each track's URI. */
    @Test
    fun replacingPathsRefusesStaleGenerationAndRebuildsAChangedTitle() {
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }).use { service ->
            val generation = service.generation
            service.append(generation, listOf("Old/one.flac", "Old/two.flac"), listOf("u1", "u2"))
            assertFalse("a stale path swap is refused", service.replacePaths(generation + 1, listOf("New/one.flac", "New/two.flac")))
            assertTrue(
                "a changed title rebuilds the library",
                service.replacePaths(generation, listOf("New/renamed.flac", "New/two.flac")),
            )
            assertTrue("the rebuilt library has a newer generation", service.generation > generation)
            assertFalse("the old generation can no longer append", service.append(generation, listOf("Old/late.flac"), null))
            val sequence = service.query("renamed")
            val answer = inbox.until { !it.refresh && it.sequence == sequence }
            val row = (answer.state as SearchState.Results).items.single { item -> item.kind == SearchResultKind.TRACK }
            assertEquals("renamed", row.name)
            assertEquals("u1", row.trackUri)
            assertEquals(2, answer.knownTracks)
        }
    }

    /** Two concurrent library replacements both publish, and the newer generation owns the final URIs. */
    @Test
    fun concurrentLibraryReplacementsRetryAndKeepTheNewestUris() {
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }).use { service ->
            val start = CountDownLatch(1)
            val returned = LongArray(2)
            val first = Thread {
                start.await()
                returned[0] = service.replaceLibrary(listOf("One/alpha.flac"), listOf("u1"))
            }
            val second = Thread {
                start.await()
                returned[1] = service.replaceLibrary(listOf("Two/beta.flac"), listOf("u2"))
            }
            first.start()
            second.start()
            start.countDown()
            first.join(ANSWER_WAIT_SECONDS * 1_000L)
            second.join(ANSWER_WAIT_SECONDS * 1_000L)
            assertFalse("the first replacement finished", first.isAlive)
            assertFalse("the second replacement finished", second.isAlive)
            assertFalse("both replacements got distinct generations", returned[0] == returned[1])
            val newest = maxOf(returned[0], returned[1])
            assertEquals("the newest published generation is current", newest, service.generation)
            val winningQuery = if (returned[0] == newest) "alpha" else "beta"
            val winningUri = if (returned[0] == newest) "u1" else "u2"
            val sequence = service.query(winningQuery)
            val answer = inbox.until { it.sequence == sequence && !it.refresh }
            val row = (answer.state as SearchState.Results).items.single { item -> item.kind == SearchResultKind.TRACK }
            assertEquals(newest, answer.generation)
            assertEquals(winningUri, row.trackUri)
        }
    }

    /** New display paths replace the folder table and keep the titles searchable. */
    @Test
    fun replacingPathsKeepsTitlesAndUpdatesFolders() {
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }).use { service ->
            val generation = service.generation
            service.append(generation, listOf("Music/Rock/song.flac", "Music/Pop/tune.flac"), listOf("u1", "u2"))
            service.query("rock")
            val before = inbox.until { !it.refresh }
            assertTrue("no top-level folder or title is named rock yet", before.state is SearchState.NoMatch)
            assertTrue(service.replacePaths(generation, listOf("Rock/song.flac", "Pop/tune.flac")))
            service.query("rock")
            val after = inbox.until { !it.refresh && it.sequence > before.sequence }
            val folder = (after.state as SearchState.Results).items.single { it.kind == SearchResultKind.FOLDER }
            assertEquals("Rock", folder.name)
        }
    }

    /** The open query is re-answered in place, with the same sequence and a growing count, while a scan runs. */
    @Test
    fun theOpenQueryRefreshesInPlaceWhileAScanRuns() {
        val tracks = buildSyntheticLibrary(artists = 20).tracks
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }, refreshIntervalMillis = 20L).use { service ->
            val generation = service.generation
            service.append(generation, tracks.take(SCAN_BATCH).map { it.displayPath }, tracks.take(SCAN_BATCH).map { it.uri })
            val sequence = service.query("ka")
            val first = inbox.until { it.sequence == sequence && !it.refresh }
            val scan = Thread {
                var from = SCAN_BATCH
                while (from < tracks.size) {
                    val to = minOf(tracks.size, from + SCAN_BATCH)
                    service.append(generation, tracks.subList(from, to).map { it.displayPath }, tracks.subList(from, to).map { it.uri })
                    from = to
                    Thread.sleep(5L)
                }
                service.setComplete(true)
            }
            scan.start()
            val counts = ArrayList<Int>()
            val sizes = ArrayList<Int>()
            while (true) {
                val answer = inbox.next()
                assertEquals("a refresh keeps the query's sequence", sequence, answer.sequence)
                assertTrue(answer.refresh)
                counts.add(answer.knownTracks)
                sizes.add((answer.state as SearchState.Results).items.size)
                if (answer.complete) break
            }
            scan.join()
            assertTrue("at least three refreshes arrived while the scan ran (${counts.size})", counts.size >= 3)
            assertEquals("counts never go backwards", counts.sorted(), counts)
            assertEquals("result lists never shrink for a growing library", sizes.sorted(), sizes)
            assertTrue("the first refresh followed the first answer", counts.first() > first.knownTracks)
            assertEquals(tracks.size, counts.last())
        }
    }

    /**
     * Types a fixed set of queries while a scan is held on a latch after its first two batches: each answer covers
     * the tracks known at that keystroke, and after the scan finishes the final answers equal the old matcher's.
     */
    @Test
    fun typingDuringASlowScanAnswersFromTheKnownTracks() {
        val library = buildSyntheticLibrary(artists = 100)
        val tracks = library.tracks
        val inbox = Inbox()
        SearchService(deliver = { inbox.answers.put(it) }, refreshIntervalMillis = 30L).use { service ->
            val generation = service.generation
            val scanned = AtomicInteger(0)
            /** Batches the scan adds before it waits for the test to finish typing. */
            val heldBatches = 2
            /** Number of tracks known when the scan reaches its latch. */
            val heldTracks = heldBatches * SCAN_BATCH
            /** Opens the scan's latch, counted down after the fixed queries are typed. */
            val releaseScan = CountDownLatch(1)
            val scan = Thread {
                var from = 0
                /** Number of batches appended so far. */
                var batches = 0
                while (from < tracks.size) {
                    val to = minOf(tracks.size, from + SCAN_BATCH)
                    service.append(generation, tracks.subList(from, to).map { it.displayPath }, tracks.subList(from, to).map { it.uri })
                    scanned.set(to)
                    from = to
                    batches += 1
                    if (batches == heldBatches) {
                        check(releaseScan.await(ANSWER_WAIT_SECONDS, TimeUnit.SECONDS)) { "the test did not release the scan" }
                    }
                }
                service.setComplete(true)
            }
            scan.start()
            val queries = listOf("k", "ka", "kal", "kalo")
            val latencies = ArrayList<Double>()
            val sizesSeen = ArrayList<Int>()
            try {
                waitUntilBlocking("the scan to reach its held batches", TimeUnit.SECONDS.toMillis(ANSWER_WAIT_SECONDS)) {
                    scanned.get() >= heldTracks
                }
                repeat(TYPED_ROUNDS) {
                    for (query in queries) {
                        val knownBefore = scanned.get()
                        val started = System.nanoTime()
                        val sequence = service.query(query)
                        val answer = inbox.until { it.sequence == sequence && !it.refresh }
                        latencies.add((System.nanoTime() - started) / 1e6)
                        assertEquals("answer covers the tracks known when typing began", knownBefore, answer.knownTracks)
                        sizesSeen.add(answer.knownTracks)
                        if (answer.state is SearchState.Results) {
                            assertTrue((answer.state as SearchState.Results).items.isNotEmpty() || knownBefore < SCAN_BATCH)
                        }
                    }
                }
            } finally {
                releaseScan.countDown()
            }
            scan.join()
            val refreshes = inbox.refreshesTaken
            latencies.sort()
            val median = latencies[latencies.size / 2]
            val p95 = latencies[(latencies.size * 95 / 100).coerceAtMost(latencies.size - 1)]
            println("D111 typed=${latencies.size} refreshes_seen=$refreshes known_range=${sizesSeen.first()}..${sizesSeen.last()} " +
                "latency_ms median=$median p95=$p95 max=${latencies.last()} " +
                "longest_push_ms=${service.longestPushMillis} mean_push_ms=${service.meanPushMillis}")
            assertEquals("the fixed queries were all typed", queries.size * TYPED_ROUNDS, sizesSeen.size)
            assertTrue("answers grew with the scan", tracks.size > sizesSeen.first())
            for (query in queries) {
                val sequence = service.query(query)
                val answer = inbox.until { it.sequence == sequence && !it.refresh }
                assertEquals(tracks.size, answer.knownTracks)
                assertTrue(answer.complete)
                assertEquals("final answer for $query", searchLibrary(query, tracks, true), answer.state)
            }
        }
    }
}
